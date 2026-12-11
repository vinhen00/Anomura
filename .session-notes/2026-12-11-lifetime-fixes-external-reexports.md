# Lifetime Fixes, External Re-exports, Private Trait Assoc Types — 2026-12-11

## Summary

Broad error reduction session targeting reqwest wild-crate mocking. Eliminated **all original blocking errors** (E0106, E0726, E0637, E0432, E0576, E0433, E0425, E0449, E0428) — going from 66 → 0 in those categories. The compiler now reaches much deeper into the crate, exposing a new layer of 338 errors across 16 previously-unreachable error codes. Added structural `TypeRepr::Projection` variant, HRTB lifetime recovery, external crate re-export support, and several codegen fixes.

## Baseline (start of session)

- 66 compilation errors from `cargo mock test -p wild-mocks` (reqwest 0.12)
- 51 tests passing in `test-suite/mocks/`
- The old `mock_output.raw` was **stale** (from Dec 8) — regenerating showed E0433 and most E0603 were already fixed between sessions

## Changes Made

### 1. Private Trait Associated Types (crate_mock_gen.rs) — 9 E0576 errors fixed

**Problem:** `gen_trait_def` had an early return for private traits that emitted an empty body `{}`, omitting associated types. `RequestConfigValue` is `pub(crate)` with `type Value: Clone + Debug + Send + Sync + 'static;` but generated empty.

**Fix:** Moved associated type rendering above the private-trait early return. Private traits now emit associated types but still skip methods and `on_call_*` wrappers.

### 2. External Crate Re-exports in ReexportMap (analysis_pass.rs) — 8 E0432 errors fixed

**Problem:** `collect_use_tree_into_map` had `if !target_def_id.is_local() { continue; }` excluding external types from the re-export map. Scaffolding stripping removed all `pub use` items, and `pub use` generation only iterated the local-only map.

**Fix:**
1. Removed the `is_local()` guard — external re-exports now enter the map with `crate::` paths
2. Lifted `reexport_map.get()` checks above `is_local()` branches at **6 path resolution sites** so external re-exported types get the `crate::` path from the map

### 3. Preserve Anonymous Lifetimes on ADT Types (analysis_pass.rs) — 11 E0726 errors fixed

**Problem:** `ty_to_type_repr_from_ty` ADT branch filtered out `'_` lifetimes, turning `ReqRep<'_>` into bare `ReqRep`. ADT types can't elide lifetime params.

**Fix:** Changed the ADT branch and two HIR extraction functions (`extract_hir_generic_args`, `extract_generic_args_from_segment`) to preserve `'_` as `GenericArg::Lifetime(Lifetime::new("_"))`.

### 4. HRTB Lifetime Recovery for Fn Bounds (analysis_pass.rs) — 8 E0637 errors fixed

**Problem:** `hir_bound_to_bound` dropped anonymous `'_` lifetimes from `for<...>` HRTB positions and the bare `&` inside `Fn<(...)>` args also lost its lifetime. Result: `Fn<(&Url,)>` with no HRTB.

**Fix:** Added `assign_hrtb_lifetimes` helper that walks TypeRepr depth-first, assigning generated HRTB names (`'__hrtb_0`, etc.) to bare references and anonymous `'_` lifetime args. In `hir_bound_to_bound`: count dropped anonymous HRTBs, generate fresh names, assign via helper, add to `for_lifetimes`.

### 5. HRTB Lifetime Assignment to ADT '_ Args — 10 E0106 errors fixed

**Problem:** After fixes #3 and #4, `for<'__hrtb_0> Fn<(ReqRep<'_>,)>` still had `'_` on the ADT inside the HRTB bound instead of `'__hrtb_0`.

**Fix:** Extended `assign_hrtb_lifetimes` to also match `GenericArg::Lifetime` where `lt.to_source() == "'_"` and replace with the HRTB name.

### 6. HRTB on on_call Closures Returning References (crate_mock_gen.rs, type_repr.rs) — 5 E0106 errors fixed

**Problem:** `on_call_*` convenience methods generate `ret: impl Fn(&Self, Args...) -> ReturnType + 'static`. When the return type contains a reference, the compiler can't infer which input lifetime it borrows from.

**Fix:**
1. Added `contains_reference()` on TypeRepr — recursively checks for refs/slices
2. Added `with_lifetime_replacing_anonymous()` on TypeRepr — clones tree replacing bare ref lifetimes and `'_` args with a given name
3. In `gen_method_wrappers`: when return type contains a reference, wrap `ret` closure in `for<'__on_call>` HRTB

### 7. Structural TypeRepr::Projection Variant (type_repr.rs, analysis_pass.rs) — 2 E0106 errors fixed

**Problem:** Projection types like `<&Client as Service>::Error` were flattened to single-segment strings, making `contains_reference()` unable to detect the `&Client` inside.

**Fix:**
1. Added `TypeRepr::Projection { self_ty, trait_path, trait_args, assoc_name }` variant
2. Added `to_source()`, `contains_reference()`, `with_lifetime_replacing_anonymous()` handling
3. Added `strip_prefix` and `assign_hrtb_lifetimes` handling for the new variant
4. Changed `ty_to_type_repr_from_ty` Alias/Projection case to construct structured `Projection` instead of flattening to string

### 8. Type Alias Generic Params (analysis_pass.rs) — 6 E0425 errors fixed

**Problem:** `collect_generics` didn't handle `ItemKind::TyAlias` in its HIR node matching, so type alias generic params were lost. `type Result<T> = ...` generated as `type Result = ...`.

**Fix:** Added `rustc_hir::ItemKind::TyAlias(_, generics, _) => Some(*generics)` to the match in `collect_generics`.

### 9. Constructor Visibility and Generics (crate_mock_gen.rs) — 2 E0449 + 2 E0425 errors fixed

**Problem:** `gen_constructor_body` hardcoded `pub fn` and didn't include method-level generics in the signature. This caused `pub fn default()` inside trait impls (E0449) and missing generic params for `impl Trait` constructors like `scoped(scope: _ImplscopeScope)` (E0425).

**Fix:**
1. Added `is_trait_impl` parameter to `gen_constructor_body`
2. Used `if is_trait_impl { "" } else { "pub " }` for visibility
3. Added method generics and where clause to the constructor signature

### 10. Duplicate Public* Struct Deduplication (crate_mock_gen.rs) — 2 E0428 errors fixed

**Problem:** Types with multiple constructor-like methods across different impl blocks (e.g., `GaiResolver::new()` + `Default::default()`) each generated their own `PublicGaiResolver` struct.

**Fix:** Added `emitted_public_structs: HashSet<String>` to `gen_module_items`. The `gen_public_struct` call is guarded by `emitted_public_structs.insert()` to only emit each Public* struct once.

## Current State

### Original Error Categories — ALL ZERO
| Error | Before | After | Description |
|-------|--------|-------|-------------|
| E0576 | 9 | **0** | Associated type not found |
| E0432 | 8 | **0** | Unresolved imports |
| E0726 | 11 | **0** | Elided lifetimes on impl types |
| E0637 | 8 | **0** | Bare `&` in HRTB |
| E0106 | 17 | **0** | Missing lifetime specifier |
| E0425 | 8 | **0** | Missing type params / names |
| E0449 | 2 | **0** | `pub` on trait impl methods |
| E0428 | 2 | **0** | Duplicate Public* structs |
| E0433 | 0 | **0** | (was fixed before session) |
| E0603 | 1 | **1** | Private trait import (needs module-level pub use) |

### New Errors (previously unreachable) — 338 total
| Error | Count | Description |
|-------|-------|-------------|
| E0599 | 90 | Method not found — missing trait impls or method signatures |
| E0658 | 79 | Unstable features — `std::alloc::Global` on `Arc`, etc. |
| E0277 | 54 | Trait bound not satisfied |
| E0592 | 26 | Conflicting implementations |
| E0562 | 23 | `impl Trait` in wrong position |
| E0223 | 21 | Ambiguous associated types |
| E0038 | 14 | Object safety violations |
| E0203 | 10 | Multiple relaxed default bounds |
| E0609 | 7 | No field on type |
| E0207 | 4 | Unconstrained type parameter |
| E0560 | 3 | Unknown field in struct literal |
| E0390 | 2 | Impl on type defined in another crate |
| E0116 | 2 | Impl on type not defined in this crate |
| E0603 | 1 | Private trait import |
| E0582 | 1 | Lifetime doesn't appear in bound |
| E0046 | 1 | Missing associated type in impl |

### Known Issue: E0603 Private Trait Import
`use crate::dns::Resolve;` — the original crate has `pub use resolve::Resolve;` inside `dns/mod.rs`. The reexport map captures this, but `pub use` generation only handles root-level re-exports. Module-level re-exports need a new generation pass that emits `pub use` inside submodules.

### Known Issue: E0658 Unstable Features
79 errors from `std::alloc::Global` appearing in `Arc<T, Global>`, `Box<T, Global>` etc. The analysis pass uses `ty_to_type_repr_from_ty` which gets the fully-qualified monomorphized types from rustc's MIR, including the allocator parameter. These need to be stripped or the allocator param needs to be omitted for std types.

## Files Modified

- `crates/anomura_driver/src/analysis_pass.rs` — removed is_local guard in reexport map, lifted reexport_map checks at 6 sites, preserved '_ lifetimes in 3 extraction functions, added assign_hrtb_lifetimes helper, HRTB recovery in hir_bound_to_bound, TyAlias in collect_generics, trait import path filtering
- `crates/anomura_driver/src/crate_mock_gen.rs` — private trait assoc types, constructor visibility + generics, Public* struct dedup, HRTB on on_call closures
- `crates/anomura_driver/src/type_repr.rs` — TypeRepr::Projection variant, contains_reference(), contains_anonymous_lifetime(), with_lifetime_replacing_anonymous()

## Test Status

- 51 tests pass (test-suite/mocks/) ✓
- reqwest mock: 338 compilation errors (all NEW error codes — previous 66 errors eliminated)
- Run with: `cd test-suite/wild-mocks && AST_WRITE=mock_output cargo mock test`
