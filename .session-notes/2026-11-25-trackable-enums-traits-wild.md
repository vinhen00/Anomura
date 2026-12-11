# Trackable Enums, Trait Helpers, Wild Crate Testing — 2026-11-25/26

## Summary

Completed trackable enum support, refactored on_call codegen with shared `OnCallContext`, added trait default on_call methods, simplified constructor bodies, and stress-tested against reqwest from crates.io (148 errors found and categorized).

## Trackable Enums — Completed

### Model changes
- `EvaluationStatus<T>` enum: `Unevaluated`, `Evaluating`, `Resolved(T)` for lazy recursive eval with cycle detection
- `Trackability` enum: `None`, `OwnField`, `Delegated(String)` — how an ADT provides `adt_mock_id()`
- Both `StructData` and `EnumData` use `EvaluationStatus<Trackability>`

### Resolution rules
- Delegation takes priority over OwnField: a struct with private fields AND a trackable inner field delegates to the inner field
- All structs start `Unevaluated`, resolved post-stripping by `resolve_all_trackability` (bottom-up module recursion)
- Enum trackable iff ALL variants have at least one trackable field (no unit variants)
- `extract_base_type_name` strips generics from type strings (e.g., `Tracked<i32>` → `Tracked`)

### Code generation
- `gen_adt_mock_id_method_struct`: emits `fn adt_mock_id(&self)` — returns `self._adt_mock_id` for OwnField, delegates for Delegated
- `gen_adt_mock_id_method_enum`: match-based accessor, finds first trackable field per variant using sibling type lookup
- `_adt_mock_id` field is private (not `pub`), only injected for `OwnField`
- `gen_impl_block` takes `trackable: bool` parameter from caller (was incorrectly derived from struct_data only)
- `gen_module_items` finds both structs AND enums for impl block target lookup

### Tests (all pass)
- `generic_trackable_enum_describe` — single trackable enum instance
- `generic_trackable_enum_two_instances` — two enum instances with independent mocks
- `delegated_trackability_all_public_struct` — AllPubTrackable (all-pub fields, wraps Tracked)
- `delegated_trackability_two_public_wrappers` — independent mocks on two AllPubTrackable instances
- `delegated_trackability_mixed_private_and_trackable` — MixedWrapper (private + trackable field → delegates)
- `delegated_trackability_two_mixed_wrappers` — independent mocks
- `delegated_trackability_generic_enum` — TrackedContainer with different variants

## OnCallContext Refactor

Extracted shared on_call body logic into `OnCallContext` struct:
- Computes: `closure_type_params_ref_str`, `closure_type_params_str`, `ret_type_str`, `full_type_tuple`, `input_access_ref`, `destructure_pattern`, `closure_args_str`
- `gen_body(method_name, mock_id_expr, object_mock_id_expr)` generates registration code
- Used by both `gen_method_wrappers` (inherent impls) and `gen_trait_on_call_method` (trait defaults)

## Trait Default on_call Methods

- `gen_trait_def` now generates `on_call_*` default methods for public traits with self-receiver methods
- `gen_trait_on_call_method` uses `OnCallContext` with `Self` as the type
- Mock ID: `type_name::<Self>().replace("::", "_")` to match concrete impl ID format
- Both concrete per-impl wrappers AND trait default methods coexist
- Not object-safe (uses `impl Fn(...)` params) — mock setup happens on concrete types

## Constructor Body Simplification

- Removed `ctx_built` check — constructors no longer panic during build phase
- Variable name cleaned: `mock_id` instead of long `{ctor_mock_id}_mock_id`
- `register_mock` calls happen once after the branch (not duplicated in each branch)
- `all_fields_satisfied` check: allows fallback construction when ALL fields have matching params (name AND type)
- Constructor structure:
```rust
let slf: Self = if context::contains_id(&mock_id) {
    let public = context::run_mock(...);
    public.into()
} else {
    Self { field1, field2, ... }  // or panic if can't construct
};
// register_mock runs once here
slf
```

## Turbofish Cleanup

Removed unnecessary turbofish from:
- `ConditionDoublePointer::from_fn` (types inferred from closure) — 6 instances
- `ReturnValDoublePointer::from_fn` (types inferred from closure) — 5 instances

Kept turbofish on (type params can't be inferred):
- `run_mock` (ReturnVal only in return position)
- `add_on_call`, `add_expectation`, `add_expectation_to_sequence`, `create_single`, `add_method_on_call` (unused type params the compiler still requires)

## Wild Crate Testing — reqwest

Created `test-suite/wild-mocks/` crate that runs `mock_crate!(reqwest)`.

### Results: 148 compilation errors in 8 categories

| Priority | Category | Count | Root Cause | Fix Approach |
|----------|----------|-------|------------|-------------|
| 1 | Private module paths | 87 | `format!("{}", ty)` gives internal paths not public re-export paths | Build re-export map from HIR `pub use` declarations |
| 2 | Private types in PhantomData | 12 | Private field types leaked into `PhantomData<PrivateType>` | Use `PhantomData<()>` for non-public field types |
| 3 | IntoUrl trait not found | 16 | Private-module trait used in bounds, no definition in mock code | Re-export map resolves this; or generate stub trait defs |
| 4 | StdError alias not found | 4 | `use std::error::Error as StdError` removed with use scaffolding | Resolve aliases to fully-qualified paths |
| 5 | `'_` in `for<'_>` | 12 | Elided lifetimes in HRTBs emitted verbatim | Replace `'_` with generated names in HRTB positions |
| 6 | `impl Trait` as generic name | 5 | `impl Classify` used literally as type param name | Generate synthetic names (`_T0`, `_T1`) |
| 7 | Ambiguous nested `impl Trait` | 3 | `Fn(T) -> impl Future<...> + 'static` ambiguous | Parenthesize nested impl Trait |
| 8 | Duplicates/visibility | 2 | Duplicate PublicPolicy, pub on trait impl | Dedup Public* per type, fix edge case |

### Key insight
Fix #1 (re-export map) would resolve categories 1, 3, and 4 — totaling **107 of 148 errors (72%)**. The re-export map needs to:
- Walk HIR `pub use` declarations to build private-path → public-path mappings
- Apply these mappings in `ty_to_type_repr` or as a post-processing pass on the model
- Handle transitive re-exports and glob imports

## Files Modified
- `crates/anomura_driver/src/crate_api.rs` — EvaluationStatus, Trackability, StructData/EnumData changes
- `crates/anomura_driver/src/analysis_pass.rs` — resolve_trackability system, extract_base_type_name
- `crates/anomura_driver/src/crate_mock_gen.rs` — OnCallContext, gen_trait_on_call_method, constructor simplification, turbofish cleanup, gen_method_wrappers refactor
- `crates/anomura_driver/src/crate_intercept.rs` — AST_WRITE debug fix
- `test-suite/fns/src/generics.rs` — AllPubTrackable, MixedWrapper, TrackedContainer
- `test-suite/mocks/src/main.rs` — updated NoDefaultStruct tests, Computable test
- `test-suite/mocks/src/generic_tests.rs` — 7 new delegated trackability tests
- `test-suite/wild-mocks/` — NEW: reqwest stress test crate
- `Cargo.toml` — added wild-mocks to workspace

## Test Status
- 51 tests pass (25 original + 20 generic + 7 delegated trackability - 1 updated)
- reqwest mock: 148 compilation errors (analysis pass succeeds, substitution pass fails)
