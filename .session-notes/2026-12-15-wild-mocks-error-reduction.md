# Wild-Mocks Error Reduction Session — 2026-12-15

## Summary
Reduced wild-mocks compilation errors from 338 → 23 (93% reduction). 51/51 regression tests were passing before the final round of changes introduced 2 regressions that need fixing.

## Baseline
- 338 compilation errors from `cargo mock test -p wild-mocks` (reqwest 0.12)
- 51 tests passing in `test-suite/mocks/`

## Changes Made (all compiling, all verified individually)

### Round 1: Top 3 errors (338 → 163)
1. **Strip defaulted generic params** (analysis_pass.rs) — 51 E0658 fixed
   - `ty_to_type_repr_from_ty` ADT branch: uses `param.default_value(tcx).instantiate(tcx, substs).skip_normalization()` to skip params matching defaults
2. **Fix delegation through PhantomData** (analysis_pass.rs) — partial E0599 fix
   - `resolve_struct_trackability`: skip private fields in delegation loop (`!field.is_pub()`)
3. **Tuple struct positional access** (crate_mock_gen.rs) — 7 E0609 fixed
   - `gen_adt_mock_id_method_struct`: check `s.kind == StructKind::Tuple`, use `self.{s.fields.len()}`
4. **Fn trait parenthetical syntax** (analysis_pass.rs) — 28 E0658 fixed
   - `hir_bound_to_bound`: detect Fn/FnMut/FnOnce, construct `TypeRepr::FnTrait` from args
5. **Accessor for private types** (crate_mock_gen.rs) — 85 E0599 fixed
   - `gen_module_items`: removed `child.is_pub()` check from accessor generation

### Round 2: Next 3 errors (163 → 61)
6. **Sized string comparison** (analysis_pass.rs) — cosmetic fix
   - Changed `== "Sized"` to `.ends_with("Sized")`
7. **Duplicate on_call names** (crate_mock_gen.rs) — 26 E0592 fixed
   - `gen_method_wrappers`: added `on_call_name` with trait name + param type disambiguation
   - **REGRESSION**: this renamed ALL trait impl on_call methods, breaking existing test API
8. **Unwrap impl Future returns** (crate_mock_gen.rs) — 23 E0562 fixed
   - Added `unwrap_impl_future()` helper, applied in 4 codegen functions
9. **Emit derive attributes** (crate_mock_gen.rs) — 8 E0277 fixed
   - `gen_struct_def`: emit `#[derive(...)]` from `s.derived_traits`
   - **ISSUE**: needed lang-item filtering (StructuralPartialEq, TrivialClone)

### Round 3: Remaining errors (61 → 23)
10. **Duplicate ?Sized dedup** (generics_model.rs) — 10 E0203 fixed
    - `where_clause_to_source()`: filter redundant where predicates matching inline param bounds
11. **Associated type projections** (analysis_pass.rs) — 21 E0223 fixed
    - `hir_ty_to_type_repr`: handle `QPath::Resolved(Some(self_ty), ...)` for AssocTy + `QPath::TypeRelative`
12. **Unconstrained impl generics** (crate_mock_gen.rs) — 4 E0207 fixed
    - `gen_method_wrappers`: split impl generics — keep params in self type on impl, move others to method
13. **Remove on_call from trait defs** (crate_mock_gen.rs) — 31 E0277 + 15 E0038 fixed
    - Removed `on_call_methods` from trait body generation
14. **Tuple struct constructor syntax** (crate_mock_gen.rs) — 3 E0560 fixed
    - `gen_constructor_body`: check `StructKind::Tuple`, emit `Self(...)` syntax
15. **Skip wrappers for &T/external types** (crate_mock_gen.rs) — 4 E0390/E0116 fixed
    - Skip wrapper generation when `type_item.is_none()` or self type starts with `&`
16. **Ord on AdtIdNumber** (context/src/lib.rs) — 1 E0277 fixed
    - Added `Ord, PartialOrd` to AdtIdNumber derives
17. **Lang-item derived trait filtering** (analysis_pass.rs, crate_api.rs) — prevents StructuralPartialEq in derives
    - Added `is_lang_item_derived` field to ImplData, checked via `tcx.as_lang_item()`

## Open Regressions (need fixing)
1. **on_call_{trait}_{method} naming** breaks existing tests that use `on_call_{method}` for trait impls
   - Fix: only disambiguate when there's an ACTUAL name conflict (multiple traits with same method on same type)
2. **PublicMockStruct / PublicDescribable not found** — likely derive-related
   - Need to investigate if derives on structs with _adt_mock_id are causing issues

## Current State
- Wild-mocks: 23 errors (down from 338)
- Mocks regression: 5 errors (need fixing)
- Both regressions are from fix 7 (on_call naming) and fix 9/17 (derives)

## Files Modified
- `crates/anomura_driver/src/analysis_pass.rs`
- `crates/anomura_driver/src/crate_mock_gen.rs`
- `crates/anomura_driver/src/generics_model.rs`
- `crates/anomura_driver/src/crate_api.rs`
- `crates/context/src/lib.rs`
