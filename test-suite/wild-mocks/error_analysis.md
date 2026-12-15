# Wild-Mocks Error Analysis — reqwest 0.12 Mock Compilation

**Generated:** 2026-12-15
**Total errors:** 338 (across 16 error codes)
**Source:** `cargo mock test -p wild-mocks` substitution pass output

---

## E0599 — Method not found (90 errors)

**Root Cause:** The codegen generates `self.adt_mock_id()` calls inside method bodies but fails to generate the `adt_mock_id()` accessor method for many structs. There are two distinct sub-patterns:

### Sub-pattern A: Missing `adt_mock_id()` impl block (majority)
Structs have the `_adt_mock_id: context::AdtMockId` field but no `impl Foo { pub fn adt_mock_id(...) }` block is generated. This happens for structs whose only impl blocks are trait impls (like `Service`, `Clone`, etc.) — the codegen only emits `adt_mock_id()` for the "inherent" impl block, and if no inherent impl exists, it's never generated.

```
error[E0599]: no method named `adt_mock_id` found for struct `blocking::body::Sender`
 --> <mock_convenience_api>:10760:98
  |
  | let mock_id = context::MockId::new_adt_instance("reqwest_blocking_body_Sender", "send", self.adt_mock_id());
  |                                                                                              ^^^^^^^^^^^ method not found
```

```
error[E0599]: no method named `adt_mock_id` found for struct `connect::ConnectorService`
```

```
error[E0599]: no method named `adt_mock_id` found for struct `connect::ConnectorBuilder`
```

### Sub-pattern B: `adt_mock_id()` on wrapper types (Pin, Arc, PhantomData, references)
When `self` is `Pin<&mut T>`, `Arc<T>`, or a generic `&T`, the codegen generates `self.adt_mock_id()` but the wrapper type doesn't have this method — it would need to deref through the wrapper.

```
error[E0599]: no method named `adt_mock_id` found for struct `std::pin::Pin<&mut async_impl::body::TotalTimeoutBody<B>>`
```

```
error[E0599]: no method named `adt_mock_id` found for struct `std::sync::Arc<blocking::wait::ThreadWaker>`
```

```
error[E0599]: no method named `adt_mock_id` found for struct `std::marker::PhantomData<T>`
 --> <mock_convenience_api>:2336:67
  |
  | pub fn adt_mock_id(&self) -> context::AdtMockId { self.config.adt_mock_id() }
  |                                                               ^^^^^^^^^^^ method not found in `PhantomData<Config>`
```

### Sub-pattern C: Generic self types
When the self type has generic parameters, the method lookup fails because the generated accessor doesn't account for the generic bounds.

```
error[E0599]: no method named `adt_mock_id` found for reference `&config::RequestConfig<T>`
```

**Fix direction:** Always generate an `adt_mock_id()` accessor for every struct that gets `_adt_mock_id`. For wrapper types (Pin, Arc), generate appropriate deref-through logic. For fields that are `PhantomData<T>`, don't chain `.adt_mock_id()` through them.

---

## E0658 — Unstable features (79 errors)

**Root Cause:** Two distinct sub-patterns, both from the analysis pass emitting fully-qualified monomorphized types from rustc internals.

### Sub-pattern A: `std::alloc::Global` allocator parameter (51 errors)
`ty_to_type_repr_from_ty` resolves types through rustc's type system which includes the default allocator parameter `std::alloc::Global` on `Arc<T, A>`, `Box<T, A>`, `Vec<T, A>`, etc. This is an unstable feature.

```
error[E0658]: use of unstable library feature `allocator_ext`
 --> <mock_convenience_api>:2323:63
  |
  | inner: std::marker::PhantomData<std::sync::Arc<ClientRef, std::alloc::Global>>,
  |                                                           ^^^^^^^^^^^^^^^^^^
```

**Fix direction:** Strip the allocator parameter from known std container types (`Arc`, `Box`, `Vec`, `Rc`, `String`, `HashMap`, `BTreeMap`, etc.) during type repr generation. If the allocator is `Global`, omit it.

### Sub-pattern B: `Fn` trait tuple syntax (28 errors)
Fn-family bounds are emitted in the internal `Fn<(Args,), Output = Ret>` syntax instead of the stable `Fn(Args) -> Ret` parenthetical syntax. This happens in trait bound generation, particularly for HRTB bounds on `impl` blocks.

```
error[E0658]: the precise format of `Fn`-family traits' type parameters is subject to change
 --> <mock_convenience_api>:20739:9
  |
  | impl<F: for<'__hrtb_0> std::ops::Fn<(&'__hrtb_0 crate::retry::Req,), Output = bool> + ...
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** Convert `Fn<(Args,), Output = Ret>` to `Fn(Args) -> Ret` in the type repr serialization. This likely needs a dedicated pass in `Bound::to_source()` or when constructing the bound from HIR.

---

## E0277 — Trait bound not satisfied (54 errors)

**Root Cause:** Three distinct sub-patterns all stemming from fields replaced with `PhantomData` losing the trait impls of the original type.

### Sub-pattern A: Missing derive-like impls (Debug, Display, Error) (~20 errors)
Unit structs and simple types that originally derived `Debug`/`Display` now only have the mock scaffolding with no derive attributes. The `impl Error for X` blocks still require `Debug + Display`.

```
error[E0277]: `error::TimedOut` doesn't implement `std::fmt::Debug`
 --> <mock_convenience_api>:974:28
  |
  | impl std::error::Error for TimedOut {
  |                            ^^^^^^^^ `std::fmt::Debug` is not implemented
```

```
error[E0277]: `error::BadScheme` doesn't implement `std::fmt::Debug`
```

```
error[E0277]: `tls::IgnoreHostname` doesn't implement `std::fmt::Debug`
```

### Sub-pattern B: Missing marker trait impls (Copy, Send, Sync) (~15 errors)
Trait impls that require `Copy`/`Send`/`Sync` fail because `PhantomData<T>` doesn't auto-derive these when `T` doesn't implement them (and the original fields with actual types did).

```
error[E0277]: the trait bound `config::TotalTimeout: std::marker::Copy` is not satisfied
 --> <mock_convenience_api>:1094:29
  |
  | impl RequestConfigValue for TotalTimeout {}
  |                             ^^^^^^^^^^^^ `Copy` not implemented
```

```
error[E0277]: `(dyn dns::resolve::Resolve + 'static)` cannot be shared between threads safely
 --> <mock_convenience_api>:18707:30
  |  — PhantomData<Arc<dyn Resolve + 'static, Global>> lacks Sync because dyn Resolve is missing Send+Sync
```

### Sub-pattern C: Complex trait bound failures (~19 errors)
Multi-layered tower `Service` bounds fail because the mock types' `PhantomData` wrappers don't satisfy the original trait bounds.

```
error[E0277]: the trait bound `FollowRedirect<Retry<Policy, HyperService>, _>: Service<_>` is not satisfied
```

```
error[E0277]: the size for values of type `Self` cannot be known at compilation time
```

**Fix direction:** For simple unit/marker structs, auto-derive `Debug`, `Clone`, `Copy` where the original type had them. For `PhantomData<dyn Trait>`, add the appropriate auto-trait bounds. For complex tower-layer bounds, may need to generate the trait impls as mocks too.

---

## E0592 — Duplicate definitions (26 errors)

**Root Cause:** When a type implements multiple traits that have the same method name (e.g., `fmt` from both `Display` and `Debug`), the codegen generates `on_call_fmt` convenience wrappers for each trait impl, all within the same inherent impl block, causing duplicate method names.

```
error[E0592]: duplicate definitions with name `on_call_fmt`
 --> <mock_convenience_api>:841:5
  |
  | pub fn on_call_fmt(...) — from Display impl
  | ...
  | pub fn on_call_fmt(...) — from Debug impl
  |     other definition for `on_call_fmt`
```

```
error[E0592]: duplicate definitions with name `on_call_from`
  — from multiple From<X> impls on the same type
```

**Fix direction:** Disambiguate `on_call_*` names when the same method name appears in multiple trait impls. Use the trait name as a suffix: `on_call_fmt_Display`, `on_call_fmt_Debug`, `on_call_from_String`, etc.

---

## E0562 — `impl Trait` in wrong position (23 errors)

**Root Cause:** The codegen preserves `impl Trait` from the original return type but places it in positions where `impl Trait` is not allowed: inside `run_mock::<..., (impl Trait)>` type parameter positions (12 errors) and as the return type of `Fn` trait bounds in `on_call_*` wrappers (11 errors).

### Sub-pattern A: `impl Trait` in generic type arguments (12 errors)

```
error[E0562]: `impl Trait` is not allowed in paths
 --> <mock_convenience_api>:1197:38
  |
  | run_mock::<(T,), (impl Sized + Future<Output = Result<Response, Error>>)>(mock_id, (url,))
  |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

### Sub-pattern B: `impl Trait` in `Fn` return position (11 errors)

```
error[E0562]: `impl Trait` is not allowed in the return type of `Fn` trait bounds
 --> <mock_convenience_api>:1209:101
  |
  | ret: impl Fn(T) -> (impl Sized + Future<Output = ...>) + 'static
  |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** Replace `impl Trait` return types with concrete type aliases or `Box<dyn Trait>` when the return type appears in a non-allowed position. For `run_mock` calls, the type parameter needs to be a concrete or boxed type. For `on_call_*` closures, the return type of the `Fn` bound cannot use `impl Trait`.

---

## E0223 — Ambiguous associated types (21 errors)

**Root Cause:** Type aliases reference associated types using the `Trait::AssocType` shorthand instead of fully-qualified `<Type as Trait>::AssocType` syntax. The analysis pass flattens projection types to `trait_path::AssocType` without preserving the self-type.

```
error[E0223]: ambiguous associated type
 --> <mock_convenience_api>:2407:36
  |
  | pub(crate) type LayeredFuture<T> = tower_service::Service::Future;
  |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = help: use <&Client as tower_service::Service>::Future
```

```
error[E0223]: ambiguous associated type
  |
  | ... tower_service::Service::Future: std::marker::Send + 'static
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Also appears in `std::convert::TryFrom::Error` patterns:

```
error[E0223]: ambiguous associated type
  |
  | std::convert::TryFrom::Error: std::convert::Into<http::Error>
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** When generating type aliases or where-clause bounds involving projection types, always use fully-qualified syntax `<SelfTy as Trait>::AssocType`. The `TypeRepr::Projection` variant exists but isn't being used for all projection types — specifically, where-clause bounds and type alias RHS positions still flatten to the ambiguous form.

---

## E0038 — Object safety / dyn compatibility violations (14 errors)

**Root Cause:** The codegen adds `on_call_*` convenience methods directly into trait definitions. These methods have `impl Fn` parameters (generic type parameters), making the trait not dyn-compatible. When the trait is used as `dyn Trait` elsewhere, the compiler rejects it.

```
error[E0038]: the trait `dns::resolve::Resolve` is not dyn compatible
  |
  | PhantomData<Arc<dyn crate::dns::resolve::Resolve + 'static, Global>>
  |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not dyn compatible
  |
  = note: method `on_call_resolve` has generic type parameters
  = note: method `on_call_resolve` references `Self` in its `where` clause
```

```
error[E0038]: the trait `retry::scope::Scope` is not dyn compatible
  — on_call_applies_to has generic params
```

```
error[E0038]: the trait `retry::classify::Classify` is not dyn compatible
  — on_call_classify has generic params
```

**Fix direction:** Don't add `on_call_*` methods directly into trait definitions when the trait is used as `dyn Trait`. Either: (a) move `on_call_*` to a separate extension trait, (b) add `where Self: Sized` bounds to the `on_call_*` methods, or (c) generate them outside the trait (in the inherent impl of concrete types that implement the trait).

---

## E0203 — Duplicate relaxed `Sized` bounds (10 errors)

**Root Cause:** Generic methods with `?Sized` bounds duplicate the bound — once in the generic parameter list and again in the where clause. The codegen emits both `<T: Serialize + ?Sized>` and `where T: Serialize + ?Sized`, resulting in `?Sized` appearing twice.

```
error[E0203]: duplicate relaxed `Sized` bounds
 --> <mock_convenience_api>:7710:40
  |
  | pub fn query<T: Serialize + ?Sized>(self, query: &T) -> RequestBuilder
  |     where T: Serialize + ?Sized {
  |              ^^^^^^^^^^^^^^^^^^^               ^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** When a `?Sized` bound appears in both the generic param list and the where clause, deduplicate it. Either emit bounds only in the where clause, or strip `?Sized` from the where clause when it's already on the param.

---

## E0609 — No field on type (7 errors)

**Root Cause:** Tuple structs (unnamed fields) have the `AdtMockId` stored as a positional field (e.g., `self.1`), but the generated `adt_mock_id()` accessor uses named field syntax `self._adt_mock_id` which doesn't exist on tuple structs.

```
error[E0609]: no field `_adt_mock_id` on type `&connect::sealed::Unnameable`
 --> <mock_convenience_api>:17287:60
  |
  | pub fn adt_mock_id(&self) -> context::AdtMockId { self._adt_mock_id }
  |                                                        ^^^^^^^^^^^^ unknown field
  = note: available fields are: `0`, `1`
```

```
error[E0609]: no field `_adt_mock_id` on type `&dns::gai::GaiResolver`
  — GaiResolver is a tuple struct: GaiResolver(PhantomData<...>, pub context::AdtMockId)
```

```
error[E0609]: no field `_adt_mock_id` on type `&dns::resolve::Name`
```

**Fix direction:** When generating the `adt_mock_id()` accessor for tuple structs, use positional access (`self.N` where N is the index of the `AdtMockId` field) instead of named access (`self._adt_mock_id`).

---

## E0207 — Unconstrained type parameter (4 errors)

**Root Cause:** The codegen emits `impl<T: Into<Body>>` blocks where `T` only appears in the method signatures (from the original generic method), not in the Self type. In the original code these were methods on a non-generic struct; the codegen lifts the method-level generic to the impl block.

```
error[E0207]: the type parameter `T` is not constrained by the impl trait, self type, or predicates
 --> <mock_convenience_api>:8590:6
  |
  | impl<T: Into<Body>> crate::async_impl::Request where T: Into<Body> {
  |      ^ unconstrained type parameter
```

**Fix direction:** Keep method-level generics on the methods, don't hoist them to `impl<T>` blocks. The original code has `impl Request { fn foo<T: Into<Body>>(...) }`, not `impl<T> Request { fn foo(...) }`.

---

## E0560 — Unknown field in struct literal (3 errors)

**Root Cause:** Constructor bodies for tuple structs use named-field struct literal syntax (`Self { _adt_mock_id: ... }`) instead of tuple struct constructor syntax (`Self(PhantomData, context::new_id())`).

```
error[E0560]: struct `dns::gai::GaiResolver` has no field named `_adt_mock_id`
 --> <mock_convenience_api>:18216:13
  |
  | Self {
  |     0: std::marker::PhantomData,
  |     _adt_mock_id: context::new_id(),
  | }
  |
  = help: `GaiResolver` is a tuple struct, use the appropriate syntax
```

**Fix direction:** Detect tuple structs during codegen and emit tuple constructor syntax instead of named-field syntax: `Self(PhantomData, context::new_id())`.

---

## E0390 — Inherent impl for primitive types (2 errors)

**Root Cause:** The original crate has `impl Service<Request<Body>> for &Client` — a trait impl on a reference type. The codegen incorrectly generates an inherent `impl &Client { ... }` block (methods on a reference), which Rust doesn't allow.

```
error[E0390]: cannot define inherent `impl` for primitive types
 --> <mock_convenience_api>:6417:1
  |
  | impl &crate::async_impl::Client {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** When the Self type of an impl block is a reference (`&T` or `&mut T`), this must be a trait impl — don't generate an inherent impl for it. Either skip it or convert the methods to the trait impl form.

---

## E0116 — Impl on external type (2 errors)

**Root Cause:** The original crate has `impl<T> RequestExt for http::Request<T>` — a trait impl on an external type. The codegen strips the trait and generates an inherent impl `impl http::Request<Body> { ... }`, which violates the orphan rule.

```
error[E0116]: cannot define inherent `impl` for a type outside of the crate
 --> <mock_convenience_api>:8656:1
  |
  | impl http::Request<crate::async_impl::Body> {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ impl for type defined outside of crate
```

```
error[E0116]: cannot define inherent `impl` for a type outside of the crate
 --> <mock_convenience_api>:9576:1
  |
  | impl http::Response<crate::async_impl::Body> {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ impl for type defined outside of crate
```

**Fix direction:** When the Self type of an impl block is an external type (not defined in the mock crate), preserve it as a trait impl rather than converting to inherent. Alternatively, skip these impl blocks entirely since the external type can't be mocked.

---

## E0603 — Private item access (1 error)

**Root Cause:** `use crate::dns::Resolve` references a re-export that is `pub(crate)` inside the `dns` submodule, but the generated `pub use` only exists at the crate root level. Module-level re-exports aren't generated.

```
error[E0603]: trait import `Resolve` is private
 --> <mock_convenience_api>:10796:17
  |
  | use crate::dns::Resolve;
  |                 ^^^^^^^ private trait import
```

**Fix direction:** Generate `pub use` items inside submodules, not just at the crate root. The re-export map correctly captures `dns::Resolve` → `resolve::Resolve`, but `pub use resolve::Resolve;` needs to appear inside `mod dns { ... }`.

---

## E0582 — Lifetime not in trait input types (1 error)

**Root Cause:** An `on_call_*` wrapper introduces a `for<'__on_call>` HRTB where the lifetime appears only in the return type, not in the input types of the `Fn` bound.

```
error[E0582]: binding for associated type `Output` references lifetime `'__on_call`,
              which does not appear in the trait input types
 --> <mock_convenience_api>:6686:216
  |
  | ret: impl for<'__on_call> Fn(...Pending) -> Pin<&'__on_call mut PendingInner> + 'static
  |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

**Fix direction:** The HRTB lifetime must appear in at least one input position. When the return type borrows from something not in the inputs, the `'__on_call` approach doesn't work. Either use a different strategy (GAT, concrete type) or only add HRTB when the lifetime appears in both input and output positions.

---

## E0046 — Missing trait items (1 error)

**Root Cause:** Private trait impl generation emits an empty `impl Trait for Type {}` without the required associated type. The early-return for private traits was partially fixed (session 2026-12-11) but missed the case where the impl body also needs to define the associated type value.

```
error[E0046]: not all trait items implemented, missing: `Value`
 --> <mock_convenience_api>:1094:1
  |
  | type Value: Clone + Debug + Send + Sync + 'static;
  |     — `Value` from trait
  | ...
  | impl RequestConfigValue for TotalTimeout {}
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `Value`
```

**Fix direction:** When generating trait impls (even for private traits), include the associated type definitions from the original impl. The concrete type for `Value` needs to come from the original impl block's associated type assignment.

---

## Summary: Prioritized Fix Categories

| Priority | Category | Errors | Error Codes | Root Cause |
|----------|----------|--------|-------------|------------|
| **1** | Strip `std::alloc::Global` | 51 | E0658 | Analysis pass includes allocator params |
| **2** | Missing `adt_mock_id()` accessor | ~60 | E0599 | Accessor not generated for all structs |
| **3** | `Fn<(Args,), Output=Ret>` → `Fn(Args) -> Ret` | 28 | E0658 | Bound serialization uses internal syntax |
| **4** | `impl Trait` in type params | 23 | E0562 | Opaque return types used in non-allowed positions |
| **5** | Ambiguous projections | 21 | E0223 | Missing fully-qualified associated type syntax |
| **6** | Duplicate `on_call_*` names | 26 | E0592 | Same method name from multiple trait impls |
| **7** | Missing trait impls (Debug, Copy, etc.) | 54 | E0277 | PhantomData fields lose auto-trait impls |
| **8** | dyn-incompatible `on_call_*` in traits | 14 | E0038 | Generic methods added to dyn-used traits |
| **9** | Duplicate `?Sized` bounds | 10 | E0203 | Bounds emitted in both param list and where clause |
| **10** | Tuple struct field access | 10 | E0609, E0560 | Named syntax for positional fields |
| **11** | Unconstrained impl generics | 4 | E0207 | Method generics hoisted to impl block |
| **12** | Impl on ref/external types | 4 | E0390, E0116 | Inherent impl on &T or external type |
| **13** | Missing assoc types in impl | 1 | E0046 | Private trait impl body is empty |
| **14** | Private re-export in submodule | 1 | E0603 | Module-level pub use not generated |
| **15** | HRTB lifetime in return only | 1 | E0582 | `'__on_call` not in Fn input types |
