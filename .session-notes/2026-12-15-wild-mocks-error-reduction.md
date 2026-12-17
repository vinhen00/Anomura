# Wild-Mocks Error Reduction Session — 2026-12-15

## Summary
Reduced wild-mocks (reqwest 0.12) compilation errors from **338 → 1** (99.7% reduction). All 51 regression tests pass. Single remaining error is E0582 (HRTB lifetime edge case).

## Baseline (start of session)
- 338 compilation errors from `cargo mock test -p wild-mocks`
- 51 tests passing in `test-suite/mocks/`
- Previous session (Dec 11) had 338 errors across 16 error codes

## Final State
- **1 compilation error** (E0582: HRTB `'__on_call` lifetime only in return type)
- **51/51 regression tests pass**
- Run with: `cd test-suite/wild-mocks && AST_WRITE=mock_output cargo mock test`

## All Changes Made (in order applied)

### 1. Strip defaulted generic params (analysis_pass.rs) — 51 E0658 fixed
`ty_to_type_repr_from_ty` ADT branch: uses `param.default_value(tcx)` → `EarlyBinder::instantiate(tcx, substs).skip_normalization()` to compare each subst against its declared default. Omits params matching defaults (e.g., `Global` allocator on `Vec<T, A = Global>`).

### 2. Skip private fields in delegation (analysis_pass.rs) — partial E0599
`resolve_struct_trackability`: added `if !field.is_pub() { continue; }` in delegation loop. Private fields become PhantomData wrappers in codegen, so delegation through them is impossible.

### 3. Tuple struct positional access (crate_mock_gen.rs) — 7 E0609 fixed
`gen_adt_mock_id_method_struct`: check `s.kind == StructKind::Tuple`, use `self.{s.fields.len()}` for positional access to appended `_adt_mock_id` field.

### 4. Fn trait parenthetical syntax (analysis_pass.rs) — 28 E0658 fixed
`hir_bound_to_bound`: detect Fn/FnMut/FnOnce in last path segment, extract params from Tuple GenericArg and Output from Binding, construct `TypeRepr::FnTrait`.

### 5. Accessor for all trackable types (crate_mock_gen.rs) — 85 E0599 fixed
`gen_module_items`: removed `child.is_pub()` check from struct AND enum accessor generation. Private types collected into the model still need accessors.

### 6. Sized string comparison (analysis_pass.rs) — cosmetic
Changed `== "Sized"` to `.ends_with("Sized")` at line ~526 for opaque type bound filtering.

### 7. Duplicate on_call disambiguation (crate_mock_gen.rs) — 26 E0592 fixed
Pre-compute `conflicting_on_call: HashSet<(self_type_name, method_name)>` per module. Pass `needs_on_call_disambiguation: bool` to `gen_method_wrappers`. Only disambiguate (append trait name + param type) when actual conflict exists. Format: `on_call_{trait}_{method}_{paramtype}`.

### 8. Unwrap impl Future returns (crate_mock_gen.rs) — 23 E0562 fixed
Added `unwrap_impl_future()` helper: detects `impl Future<Output=T>` → extracts `T`. Applied in `gen_mock_fn_body`, `gen_mock_method_body`, `gen_fn_wrappers`, `gen_method_wrappers`.

### 9. Emit derive attributes (crate_mock_gen.rs) — 8 E0277 fixed
`gen_struct_def`: emit `#[derive(...)]` from `s.derived_traits` for all struct kinds (unit, tuple, named).

### 10. Lang-item derived trait filtering (analysis_pass.rs, crate_api.rs) — prevents StructuralPartialEq/TrivialClone in derives
Added `is_lang_item_derived: bool` field to `ImplData`. In `collect_impl_item`: check `trait_name` for `"StructuralPartialEq" | "TrivialClone"` specifically (NOT all lang items — many standard derives like Clone, Copy, PartialEq ARE lang items). `populate_derived_traits` skips impls where `is_lang_item_derived == true`.

### 11. Duplicate ?Sized dedup (generics_model.rs) — 10 E0203 fixed
`GenericParams::where_clause_to_source()`: build map of inline param bounds, filter out where-clause predicates whose bounds are all already on the matching param.

### 12. Associated type projections (analysis_pass.rs) — 21 E0223 fixed
`hir_ty_to_type_repr`: handle `QPath::Resolved(Some(self_ty), path)` for `DefKind::AssocTy` → construct `TypeRepr::Projection`. Also handle `QPath::TypeRelative` using `segment.res.opt_def_id()` → parent trait.

### 13. Unconstrained impl generics (crate_mock_gen.rs) — 4 E0207 fixed
`gen_method_wrappers`: for trait impls, split impl generics — params referenced in self type stay on `impl`, others move to method. Uses string `contains()` check on struct_type_path.

### 14. Remove on_call from trait defs (crate_mock_gen.rs) — 31 E0277 + 15 E0038 fixed
Removed `on_call_methods` from trait body generation in `gen_trait_def`. Concrete per-impl wrappers via `gen_method_wrappers` provide the on_call API instead. Preserves dyn-compatibility and avoids Self-sized issues.

### 15. Tuple struct constructor syntax (crate_mock_gen.rs) — 3 E0560 fixed
`gen_constructor_body`: check `StructKind::Tuple`, emit `Self(...)` syntax instead of `Self { ... }`.
`gen_public_struct`: same fix for `Into` impl body.

### 16. Skip wrappers for &T/external types (crate_mock_gen.rs) — 4 E0390/E0116 fixed
Skip wrapper generation when `type_item.is_none()`, `struct_type_path.starts_with('&')`, or self_type is external (contains `::` without `crate::` prefix).

### 17. Ord on AdtIdNumber (context/src/lib.rs) — 1 E0277 fixed
Added `Ord, PartialOrd` to `AdtIdNumber` derives.

### 18. is_constructor crate:: prefix (crate_mock_gen.rs) — fixed PublicStruct regression
`is_constructor`: also match `crate::StructName` and `module::StructName` patterns via `.ends_with()`.

### 19. PublicStruct generics from struct, not impl (crate_mock_gen.rs) — 2 E0107 fixed
`ret_override` computation: use `struct_data.generics.to_args()` instead of `imp.generics.to_args()`.

### 20. Private trait impl associated types (crate_mock_gen.rs) — 1 E0046 fixed
`gen_impl_block`: for private trait impls, emit associated types before early return (was returning empty body `{}`).

### 21. External type enum trackability (crate_mock_gen.rs) — 1 E0599 fixed
`gen_adt_mock_id_method_enum`: skip external types when matching trackable fields. Compare `full_base` (path without generics) against `base` name. Generate panic arm for variants with only external trackable fields.

### 22. Module-level pub use reexports (analysis_pass.rs) — not needed in the end
Extended reexport generation to handle deeper paths (3+ segments). Stored on child modules via `find_module` recursive lookup.

### 23. Pub(crate) trait imports (analysis_pass.rs) — 1 E0603 fixed
`collect_module`: added `imports_any_local_trait()` helper. When a scaffolding `use` statement imports a local trait (recursively checks nested items), prefix it with `pub(crate)`.

## Remaining Error (1)
**E0582**: `binding for associated type Output references lifetime '__on_call which does not appear in the trait input types`
- Location: `on_call_inner` for `Pending` struct
- The method `inner()` returns `Pin<&mut PendingInner>` — a reference that borrows from self through Pin deref
- The HRTB `for<'__on_call>` on the ret closure puts `'__on_call` on the return type but it doesn't appear in any input param (self is `Pin<&mut Pending>` without the lifetime)
- Needs proper design: either tie the lifetime to the self param, or use a different approach for methods whose return borrows through wrapper types

## Files Modified
- `crates/anomura_driver/src/analysis_pass.rs` — fixes 1, 2, 4, 6, 10, 12, 22, 23
- `crates/anomura_driver/src/crate_mock_gen.rs` — fixes 3, 5, 7, 8, 9, 13, 14, 15, 16, 18, 19, 20, 21
- `crates/anomura_driver/src/generics_model.rs` — fix 11
- `crates/anomura_driver/src/crate_api.rs` — fix 10 (is_lang_item_derived field)
- `crates/context/src/lib.rs` — fix 17 (Ord on AdtIdNumber)

## Key Design Decisions
- **on_call_* removed from trait definitions** — moved to concrete per-impl wrappers to preserve dyn-compatibility
- **on_call disambiguation only when conflict exists** — pre-computed conflict set per module, non-conflicting methods keep bare `on_call_{method}` name
- **Lang-item filtering by name, not by tcx.as_lang_item()** — because standard derives (Clone, Copy, PartialEq, PartialOrd) ARE also lang items
- **External type detection** — full path comparison (strip generics, check for `::` segments) rather than DefId-based lookup
- **impl Future unwrapping** — async fn return types desugared to `impl Future<Output=T>` are unwrapped to `T` for use in turbofish and closure bounds
