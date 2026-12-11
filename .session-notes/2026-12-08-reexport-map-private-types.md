# Re-export Map Fixes + Private Type Collection — 2026-12-08

## Summary
Major improvements to path resolution for wild-crate mocking. Went from 609 → 221 compilation errors on reqwest (64% reduction). Fixed re-export map gaps, added `crate::` prefix for local types, collected private ADTs/type aliases, and added `self_type_id` to `ImplData` for O(1) type lookups.

## Baseline (start of session)
- 609 compilation errors from `cargo mock test -p wild-mocks` (reqwest 0.12)
- 51 tests passing in `test-suite/mocks/`
- 148 errors reported in Nov 25 session notes (error count increased between sessions — possibly different reqwest version or accumulated code changes)

## Changes Made

### 1. Re-export Map: HIR Path Resolution (analysis_pass.rs)
**Problem:** `hir_ty_to_type_repr` and `hir_bound_to_bound` used raw `tcx.def_path_str(def_id)` for local types without checking the re-export map, producing bare paths like `error::BoxError` instead of `crate::error::BoxError`.

**Fix:** Three locations now check the re-export map first:
- `hir_ty_to_type_repr` → `Res::Def(_, def_id)` branch
- `hir_bound_to_bound` → trait path resolution via `poly.trait_ref.path.res`
- `TraitObject` case → `poly_ref.trait_ref.path.res`

All three use the same pattern: check reexport map → public path, else `format!("crate::{}", def_path_str)`.

### 2. `crate::` Prefix for Local Types (analysis_pass.rs)
**Problem:** Local types not in the reexport map got bare paths like `retry::Builder` which don't resolve from other modules.

**Fix:** All four local-type fallback paths now use `crate::` prefix:
- `ty_to_type_repr_from_ty` ADT branch
- `hir_ty_to_type_repr` Res::Def branch
- `hir_bound_to_bound` trait resolution
- `TraitObject` case

### 3. `strip_prefix` Updated for `crate::` Paths (analysis_pass.rs)
**Problem:** `strip_prefix` previously skipped ALL `crate::` paths (preserving them as absolute). With the new `crate::` prefix on all local types, intra-module types like `crate::async_impl::client::Pending` inside the `async_impl::client` module need their prefix stripped to just `Pending`.

**Fix:** When a `crate::` path starts with `crate::` + current module prefix, strip both to get the local name. Otherwise leave the absolute `crate::` path intact.

### 4. Root `pub use` Generation (analysis_pass.rs)
**Problem:** The reexport map creates `crate::Proxy` type references, but no actual `pub use proxy::Proxy;` exists at the crate root in the generated code.

**Fix:** `collect_crate_api` now generates `pub use` statements from the reexport map for all root-level re-exports (entries where public_path = `crate::TypeName`). Uses `tcx.def_path_str(def_id)` for the internal path.

### 5. Scaffolding `pub use` Stripping (crate_intercept.rs)
**Problem:** The original crate's `pub use` statements retained in scaffolding conflict (E0252) with our generated `pub use` statements.

**Fix:** `crate_intercept.rs` now strips all `pub use` items from the scaffolding after the initial retain step. Our generated code handles all public re-exports.

### 6. Use Statement Filtering (analysis_pass.rs)
**Problem:** Module `use` statements from the original crate reference private internal paths that don't exist in the mock.

**Fix:** Added `use_tree_has_unresolvable_local_target()` — checks each use tree's target DefIds. Filters out imports of local private non-trait items not in the reexport map. Keeps trait imports (may be needed for bounds/impls) and external crate imports.

### 7. Private Type Collection (analysis_pass.rs, crate_api.rs)
**Problem:** Private types like `Kind`, `BoxError`, `KeepCoreThreadAlive`, `Intercept` are referenced by public API types (in PhantomData fields, function params, generic bounds) but weren't collected because the analysis pass skipped non-public items.

**Fix:**
- Relaxed visibility filter in both `collect_crate_api` and `collect_module` to also collect private structs, enums, and type aliases regardless of visibility
- Added `TypeAlias(TypeAliasData)` variant to `ItemKind` with `generics: GenericParams` and `target: TypeRepr`
- Added `collect_type_alias()` function
- Fixed `collect_struct` and `collect_enum` to use actual `tcx.visibility()` instead of always `Visibility::Public`
- Added `TypeAlias` handling to `strip_item_prefixes`
- Added `TypeAlias` emission in `gen_module_items`

### 8. `self_type_id` on ImplData (crate_api.rs, analysis_pass.rs, crate_mock_gen.rs)
**Problem:** `gen_module_items` did a name-based sibling search to find the target type of an impl block. This failed for cross-module impls and was O(n).

**Fix:**
- Added `self_type_id: Option<ItemId>` to `ImplData`
- Changed `known_types_and_traits` to return `HashMap<String, ItemId>` instead of `HashSet<String>`
- `collect_impls_from_iter` now stores the resolved type ItemId on the impl
- `gen_module_items` uses `imp.self_type_id` directly for O(1) lookup

### 9. Private Type Codegen Handling (crate_mock_gen.rs)
- `gen_module_items`: Struct/enum adt_mock_id generation only for public types
- `gen_module_items`: Added `target_is_private` check using `self_type_id` to skip mock wrapper generation (on_call, expect, Predicate*, Return*, Public*) for private types
- `gen_impl_block`: Added `target_is_private` parameter. When true, constructors use `gen_mock_method_body` instead of `gen_constructor_body`, avoiding references to `Public*` structs that don't exist for private types
- Added `TypeAlias` emission: `{vis}type {name}{generics}{where} = {target};`

## Current State: 73 Coded Errors, 0 Parse Errors (88% reduction from 609)

| Category | Count | Root Cause |
|----------|-------|------------|
| E0106: missing lifetimes | 17 | Lifetime elision in HRTB Fn<(...)> syntax, closure returns, type projections |
| E0433: bare module paths | 16 | `config` (9), `connect` (5), `dns` (2) bare refs in generated code |
| E0726: elided lifetimes on impl | 11 | `impl ReqRep` needs `impl ReqRep<'_>`, `Vectored`, `Escape` same |
| E0637: bare `&` in Fn<> | 8 | `Fn<(&Url,)>` needs `for<'a> Fn<(&'a Url,)>` — HRTB desugar residue |
| E0432: unresolved imports | 8 | External re-exports (Url, Method, header) not in generated root |
| E0425: missing `T` / names | 8 | Type params in type aliases; `_ImplscopeScope` sanitization |
| E0449: pub on trait impl | 2 | `pub fn default()` in trait impls |
| E0428: duplicate Public* | 2 | Multiple Default impls for same type |
| E0603: private trait import | 1 | `Resolve` trait imported privately |

## Change 10: Private Items Use `pub(crate)` Visibility (crate_mock_gen.rs)
Private modules, type aliases, and traits changed from no visibility to `pub(crate)`:
- `gen_module_items`: Private modules → `pub(crate) mod` (was `mod`)
- `gen_module_items`: Private type aliases → `pub(crate) type` (was `type`)
- `gen_trait_def`: Private traits → `pub(crate) trait` (was `trait`)
This preserves API semantics — `pub(crate)` only allows internal `crate::` paths to resolve, no external access.

## Change 11: Filter `for<'_>` Anonymous Lifetimes in HRTB (analysis_pass.rs)
Two locations in ForLifetimes collection (hir_bound_to_bound + collect_generics where-clause) now filter out `'_` lifetimes, same as all other lifetime collection points. `for<'_> Fn<(&Url,)>` becomes `Fn<(&Url,)>` — valid Rust with implicit HRTB. Eliminated 18 of 26 E0637 errors.

## Change 12: Sanitize `impl Trait` Parameter Names (analysis_pass.rs)
Added `sanitize_type_param_name()` that converts `"impl FnOnce() -> Url"` → `"_ImplFnOnceUrl"`. Applied in three locations: `collect_generics` (TypeParam name), `hir_ty_to_type_repr` (TyParam resolution), `ty_to_type_repr_from_ty` (Param resolution). Deterministic — same input produces same output at all sites. Eliminated all 30 `impl Trait` parse errors.

## Change 13: Parenthesize Ambiguous `+` in Type Positions (type_repr.rs)
- `Reference::to_source()`: When inner is `DynTrait` with bounds/lifetime, wrap in parens: `&(dyn Error + 'static)`
- `ImplTrait::to_source()`: When additional bounds exist, always wrap: `(impl Future + 'static)`
Eliminated all 17 ambiguous `+` parse errors. Zero parse errors remaining.

## Change 14: Disambiguate Duplicate Predicate*/Return* Struct Names (crate_mock_gen.rs)
Added `trait_name: Option<&str>` parameter to `gen_method_wrappers`. When inside a trait impl, the first param type is sanitized and appended to the suffix: `PredicateBodyFrom` → `PredicateBodyFrom_bytesBytes`. Eliminated 18 of 20 E0428 errors (remaining 2 are PublicGaiResolver/PublicPolicy duplicates).

## Detailed Issue Analysis for Remaining 155 Errors

### Issue 1: `impl Trait` Emitted as Generic Parameter Name (~30 parse errors)
**What happens:** When original code has `fn foo(x: impl SomeTrait)`, the codegen emits `impl Trait` literally as a generic type parameter name:
```rust
// Generated (broken):
pub fn if_no_url<impl FnOnce() -> Url: std::ops::FnOnce<(), Output = url::Url>>(...)
// Should be:
pub fn if_no_url<_T0: std::ops::FnOnce<(), Output = url::Url>>(...)
```
**Affected methods:** `if_no_url`, `unix_socket`, `add_crls`, `use_preconfigured_tls`, `classify`, `scoped`, `read_pem_certs` (and their `on_call_*` wrappers)
**Root cause:** In analysis pass, `impl Trait` params are collected with their original HIR name which is literally `"impl FnOnce() -> Url"`. The codegen then uses this as a generic parameter name.
**Fix location:** `collect_generics` or `collect_method_from_impl` in analysis_pass.rs — when a type parameter name starts with `impl `, replace with synthetic `_ImplN` or `_T0` etc.
**Impact:** 30 errors (15 original + 15 on_call wrappers). Each error kills its enclosing `impl` block but doesn't cascade further.

### Issue 2: Ambiguous `+` in Nested Return Types (~17 parse errors)
**What happens:** `impl Fn(T) -> impl Future<...> + 'static` is ambiguous — the `+ 'static` could bind to either the outer `impl Fn` or the inner `impl Future`. Similarly `Option<&dyn Error + 'static>`.
**Two sub-patterns:**
- `impl Fn(...) -> impl Trait + 'static` (11 errors) — need parens: `impl Fn(...) -> (impl Trait + 'static)`
- `Option<&dyn Error + 'static>` (6 errors) — need parens: `Option<&(dyn Error + 'static)>`
**Root cause:** `TypeRepr::to_source()` emits `impl Trait + 'static` and `&dyn Trait + 'static` without parentheses. When these appear inside generic type arguments or as nested return types, the parser can't disambiguate.
**Fix location:** `TypeRepr::to_source()` in type_repr.rs — wrap `ImplTrait` and `DynTrait` with lifetime bounds in parentheses when they appear in nested positions (inside generics or as return types of closure/fn types).

### Issue 3: `for<'_>` Anonymous Lifetime in HRTB (26 E0637 errors)
**What happens:** Generated code emits `for<'_>` with the anonymous lifetime, and bare `&` without lifetime inside the bound:
```rust
// Generated (broken):
impl<F: for<'_> Fn<(&retry::Req,), Output = bool>> Scope for ScopeFn<F>
// Should be:
impl<F: for<'a> Fn<(&'a retry::Req,), Output = bool>> Scope for ScopeFn<F>
```
**Root cause:** When the analysis pass encounters HRTB lifetimes, the anonymous `'_` lifetime is preserved literally in the `ForLifetimes` structure. The `&` reference inside the bound also loses its lifetime annotation.
**Fix location:** `hir_bound_to_bound` or `collect_generics` in analysis_pass.rs — when a `for<...>` bound contains `'_`, replace with a generated named lifetime `'__a` and thread it through references in the bound.
**Impact:** 26 errors across `Proxy::custom`, `ScopeFn`, `ClassifyFn` impls and their `on_call_*` wrappers.

### Issue 4: Missing/Elided Lifetime Parameters (28 errors: E0106×17 + E0726×11)
**Three sub-patterns:**
1. **`impl ReqRep` without required `<'_>`** (8 × E0726 + 2 × E0726 for `Vectored`, `Escape`): Types with lifetime params emit `impl ReqRep` instead of `impl ReqRep<'_>`.
2. **Missing lifetime in closure return** (7 × E0106): `Fn(&Attempt<'a>) -> &url::Url` needs `&'a url::Url`.
3. **Dropped lifetime params in HRTB** (10 × E0106): `for<'_> Fn<(ReqRep,)>` where `ReqRep<'a>` needs its lifetime param.
**Root cause:** The analysis pass doesn't track which types have required lifetime parameters. When generating convenience API methods that return borrowed data, lifetime annotations are lost.
**Fix location:** Type serialization — when emitting a Named type that has lifetime params in its definition, include them. For closure return types with borrows, propagate the input lifetime.

### Issue 5: Duplicate PredicateBodyFrom/ReturnBodyFrom (20 E0428 errors)
**What happens:** Multiple `impl From<X> for Body` trait impls (for different `X`) each generate their own `PredicateBodyFrom` / `ReturnBodyFrom` structs with the same name.
**Root cause:** `gen_method_wrappers` generates these per-method, but the naming scheme doesn't distinguish between different `From<X>` impls.
**Fix location:** `gen_method_wrappers` in crate_mock_gen.rs — include the trait impl's input type in the struct name, e.g., `PredicateBodyFrom_String`, `PredicateBodyFrom_Bytes`.

### Issue 6: Bare Module Paths in Impl Blocks (16 E0433 errors)
**Breakdown:** `config` (9), `connect` (5), `dns` (2)
**What happens:** Trait impl blocks inside private submodules reference sibling modules with bare paths:
```rust
// Inside connect::verbose module:
impl<T: crate::connect::TlsInfoFactory> connect::TlsInfoFactory for Verbose<T>
//                                       ^^^^^^^ bare, should be crate::connect
```
**Root cause:** These bare paths come from `hir_bound_to_bound` or impl trait-ref resolution where the trait path was resolved to a module-relative path instead of an absolute `crate::` path. The `crate::` prefix logic works for ADT types and most traits, but some impl block trait references use bare module paths.
**Fix location:** Need to investigate — likely the trait_ref in `collect_impl_item` or the impl block's self_type resolution path that bypasses the reexport map.

### Issue 7: Unresolved External Re-exports (8 E0432 errors)
**What happens:** Module `use` statements reference `crate::header`, `crate::Url`, `crate::Method`, `crate::StatusCode` — these were `pub use` from external crates (http, url) in the original reqwest, stripped from scaffolding.
**Breakdown:**
- `use crate::header::*` (4 errors) — was `pub use http::header` at root
- `use crate::{Method, Url}` / `use crate::Url` (3 errors) — was `pub use http::Method`, `pub use url::Url`
- `use crate::{StatusCode, Url}` (1 error) — same
**Fix:** Generate `pub use` for external-crate re-exports. The reexport map currently only maps LOCAL types. Need to extend it to also capture `pub use external_crate::Type` declarations and generate corresponding `pub use` at root.

### Issue 8: Type Params in Type Aliases (6 E0425 errors — all `T`)
**What happens:** Type aliases with generic params emit `T` without declaring it:
```rust
pub type Result = std::result::Result<T, crate::Error>;  // T not declared
type MaybeCookieService = T;  // T not declared
```
**Root cause:** `collect_type_alias` uses `hir_ty_to_type_repr` for the target type, which correctly resolves `T` to `TypeRepr::Named { path: "T" }`. But the `collect_generics` call might not capture the type alias's own generic params correctly when they're inherited from surrounding context.
**Fix location:** `collect_type_alias` in analysis_pass.rs — verify that `collect_generics(tcx, def_id, reexport_map)` correctly captures type params for type aliases. For aliases like `type Result<T, E> = std::result::Result<T, E>`, the `T` and `E` should appear in generics.

### Issue 9: `pub` on Trait Impl Methods (2 E0449 errors)
**What happens:** `pub fn default() -> GaiResolver` inside `impl Default for GaiResolver` — trait impl methods can't have visibility qualifiers.
**Root cause:** The analysis pass sets `Visibility::Public` on all trait impl methods, and codegen emits `pub` based on that.
**Fix location:** `gen_impl_block` in crate_mock_gen.rs — when emitting trait impl methods (is_trait_impl = true), strip `pub` from the method signature.

### Issue 10: Last E0603 — Private Trait Import (1 error)
**What happens:** `trait import 'Resolve' is private` — a use statement imports a private trait.
**Root cause:** The use statement `use resolve::{..., Resolve, ...}` imports `Resolve` which is a pub(crate) trait, but the import itself is not marked pub.
**Fix:** This is a use-statement filtering issue — the import of a private trait should either be rewritten or the trait made accessible.

## Known Issues / Next Steps

### Resolved This Session
1. ~~**Public* wrappers for private types**~~ (was 32 E0425 errors) — FIXED: `gen_impl_block` now takes `target_is_private` param and uses `gen_mock_method_body` for constructors on private types. `Public*` E0425 errors dropped to 0.

### High Priority
2. **Bare module paths in private modules** (16 E0433): Types inside private submodules (like `connect::sealed::Conn`) appear with bare `connect::` paths in trait impl blocks. These come from `impl` blocks collected inside private submodules where the path is relative to the parent. Need `crate::` prefix on these paths too — likely a gap in how impl block self-types/trait-refs are resolved.

3. **E0603 private submodule access** (37 errors): Private submodules like `connect::sealed`, `dns::resolve`, `connect::uds` are referenced by `crate::connect::sealed::Conn` etc. The types exist in the model but the submodule paths aren't accessible because the submodules are `mod` (private). Need to either make these submodules `pub(crate)` in the generated code, or use re-exports to surface the types.

### Medium Priority
4. **`impl Trait` as generic name** (30 parse errors): Convert `<impl FnOnce() -> Url: ...>` to `<_T0: ...>` with synthetic names
5. **Ambiguous `+`** (17 parse errors): Parenthesize `impl Trait + 'static` in nested positions
6. **`for<'_>` lifetimes** (26 E0637): Replace `'_` with generated named lifetimes in HRTB positions
7. **Missing lifetimes** (28 E0106/E0726): Propagate lifetime params to types that require them

### Low Priority
8. **Duplicate Predicate*/Return* names** (20 E0428): Include trait impl input type in struct name
9. **External re-exports** (8 E0432): Generate `pub use url::Url;`, `pub use http::Method;` etc. at root
10. **`pub` on trait impls** (5 E0449): Strip `pub` from methods inside trait impl blocks

## Files Modified
- `crates/anomura_driver/src/analysis_pass.rs` — re-export map fixes, crate:: prefix, private type collection, self_type_id population, use-statement filtering, type alias collection
- `crates/anomura_driver/src/crate_api.rs` — `TypeAlias(TypeAliasData)` variant, `self_type_id` on ImplData
- `crates/anomura_driver/src/crate_mock_gen.rs` — TypeAlias emission, target_is_private check, self_type_id usage
- `crates/anomura_driver/src/crate_intercept.rs` — Strip pub use from scaffolding

## Test Status
- 51 tests pass (test-suite/mocks/) ✓
- reqwest mock: 221 compilation errors (analysis pass succeeds, substitution pass fails)
