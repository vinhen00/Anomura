# Paths, Generics Tests, Mock ID Discrimination, Trackable Enums — 2026-11-24

## Summary

Four areas of work: (1) moved wrappers into modules and removed use-statement scaffolding, (2) wrote generic mock tests, (3) added type_name-based mock ID discrimination for generics, (4) began trackable enum support with a new recursive trackability model.

## Part 1: Wrapper Locality + Use Statement Removal

Moved all wrapper code (on_call/expect/Predicate/Return/PublicFoo) from crate root into the same module as their definitions. This solved the submodule type qualification issue (`Pair<B, A>` not found at root level).

### Changes
- `gen_crate_from_model` — removed `root_wrappers`, single-pass output
- `gen_module_items` — wrappers emitted into module-local `source`; removed `root_wrappers` parameter
- `gen_fn_wrappers` — takes `mock_prefix` instead of `crate_name` for correct submodule mock IDs
- `gen_fn_wrappers_with_prefix` — deleted entirely (no longer needed)
- `public_struct_name` — simplified to `Public{Name}` (no module encoding)
- `gen_constructor_body` — references `PublicFoo` locally (no `crate::` prefix)
- `crate_intercept.rs` — removed `ast::ItemKind::Use(..)` from scaffolding retention
- Test paths updated: `fns::on_call_nested_deep_fn` → `fns::a::nested::on_call_deep_fn`
- `Pair::swap` restored (was removed due to path issue, now works)

### New wrapper API pattern
- Root-level: `fns::on_call_foo(...)` (unchanged)
- Submodule: `fns::a::nested::on_call_deep_fn(...)` (was `fns::on_call_nested_deep_fn`)
- Method: `fns::generics::Wrapper::<u32>::on_call_get(...)` (in-module)

## Part 2: Generic Mock Tests

Created `test-suite/mocks/src/generic_tests.rs` with 18 tests covering:
- Generic free functions (transform<u32>, transform<String>, display_clone)
- Type discrimination (independent mocks for u32 vs i64)
- Generic struct methods (Wrapper::get, into_inner, display)
- Multi-param generics (Pair::swap)
- Bounded/where-clause generics (Bounded::cloned, WhereClauseStruct::debug_str)
- Trait impl on generic struct (Converter for Wrapper<u32>)
- Generic enum methods (MaybeOwned::is_empty, unwrap)
- Instance-scoped mocks (Tracked<u32>, two independent instances)
- Sequences (transform<u32> 3-step, transform<String> 2-step)
- Expect (transform<u32> called once)

Added `Tracked<T: Default>` struct with private field to `fns/src/generics.rs`.

**Known issue:** `Vec<u8>` return type causes data corruption in mock dispatch (pre-existing pointer casting issue in context crate).

## Part 3: Generic Mock ID Discrimination

Different monomorphizations now get different mock IDs using `std::any::type_name`.

### New codegen helpers
- `gen_type_suffix_expr(generics)` — generates `format!("_{}", type_name::<T>())` for type params
- `gen_mock_id_expr(base_id, generics)` — full mock ID expression (static for non-generic, format! for generic)
- `combine_generics(impl_generics, method_generics)` — merges for mock ID computation

### Updated dispatch and wrapper code
- `gen_mock_fn_body` — uses `_mock_id_str` computed at runtime for generic fns
- `gen_mock_method_body` — takes `impl_generics` param, combines with method generics
- `gen_fn_wrappers` — on_call/expect/sequence use runtime mock ID expression
- `gen_method_wrappers` — on_call uses type-suffixed mock IDs

For non-generic items, mock IDs remain static strings (no runtime overhead).

### MaybeTypeId exploration (abandoned)
Explored autoref trick and min_specialization for `TypeId`-based discrimination. Neither works in generic contexts without full `specialization` feature. Sticking with `type_name` for now.

## Part 4: Trackable Enum Support (IN PROGRESS)

### New model types (`crate_api.rs`)

```rust
pub enum EvaluationStatus<T> { Unevaluated, Evaluating, Resolved(T) }

pub enum Trackability {
    None,                    // Not trackable
    OwnField,               // Has own _adt_mock_id field (struct with private fields)
    Delegated(String),       // Delegates to a contained trackable field
}
```

Both `StructData` and `EnumData` now have `trackability: EvaluationStatus<Trackability>`.

### Trackability rules
- Struct with private field → `Resolved(OwnField)` immediately
- Struct with all-public fields → check if any field's type is trackable → `Delegated(field_name)` or `None`
- Enum → ALL variants must have at least one trackable field → `Delegated("_match")` or `None`
- Unit variants make an enum non-trackable
- Recursive evaluation with cycle detection (`Evaluating` state → not trackable)

### Analysis pass changes
- `collect_struct` — sets `OwnField` for private fields, `Unevaluated` otherwise
- `collect_enum` — always starts `Unevaluated`
- `resolve_trackability` — new post-processing step, replaces `compute_enum_trackability`
- `resolve_type_trackability` — recursive resolver with cycle detection
- `resolve_struct_trackability` / `resolve_enum_trackability` — type-specific logic

### Codegen changes (DONE)
- `gen_adt_mock_id_method_struct` — generates `fn adt_mock_id(&self) -> AdtMockId { self._adt_mock_id }`
- `gen_adt_mock_id_method_enum` — generates match-based accessor, finds first trackable field per variant
- Struct `_adt_mock_id` field changed from `pub` to private (access via method only)

### Codegen changes (TODO)
- Update all `self.adt_mock_id` → `self.adt_mock_id()` in dispatch/wrapper/constructor code
- Fix `gen_module_items` to look up enums alongside structs for impl block handling
- Skip constructor/PublicFoo logic for enums
- Tests: add trackable enum definitions and tests

## Files Modified
- `crates/anomura_driver/src/crate_api.rs` — EvaluationStatus, Trackability, updated StructData/EnumData
- `crates/anomura_driver/src/analysis_pass.rs` — resolve_trackability system, updated collection
- `crates/anomura_driver/src/crate_mock_gen.rs` — wrapper locality, mock ID discrimination, adt_mock_id methods
- `crates/anomura_driver/src/crate_intercept.rs` — removed Use from scaffolding
- `test-suite/fns/src/generics.rs` — Pair::swap restored, Tracked<T> added
- `test-suite/mocks/src/main.rs` — updated wrapper paths, added generic_tests module
- `test-suite/mocks/src/generic_tests.rs` — NEW: 18 generic mock tests

## Test Status
- 38 tests pass (25 original + 13 generic) — before trackable enum changes
- Compilation clean after trackable model changes (codegen references updated)
- Full e2e test not yet run after trackable changes (dispatch code still uses field access)

## Remaining Tasks (trackable enums)
1. Update `self.adt_mock_id` → `self.adt_mock_id()` in all dispatch code
2. Fix `gen_module_items` enum impl block handling
3. Handle `OwnField` vs `Delegated` in struct `_adt_mock_id` field injection + `adt_mock_id()` method
4. Add trackable enum tests
5. Run full e2e tests
