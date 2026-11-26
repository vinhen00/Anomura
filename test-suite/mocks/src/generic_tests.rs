//! Tests for generic definitions in the mock framework.
//!
//! These tests verify that the mock system correctly handles generic functions,
//! structs, enums, and traits — including type parameters, trait bounds, where
//! clauses, and lifetime parameters.
//!
//! Each test registers a mock via `on_call_*` / `expect_*`, finalizes the context,
//! then calls the original API and asserts the mock was invoked.

use context::TimesModifier::Once;

// ─── Generic free functions ──────────────────────────────────────────────────

/// Mock a generic function with a concrete type argument.
/// `transform<T: Clone>(value: T) -> T` is called with `T = u32`.
#[test]
fn generic_fn_transform_u32() {
    fns::generics::on_call_transform(|_: &u32| true, |x: u32| x * 10);
    context::finish_building_context();

    let result = fns::generics::transform(5u32);
    assert_eq!(result, 50);
}

/// Mock a generic function with a different concrete type.
/// `transform<T: Clone>(value: T) -> T` called with `T = String`.
#[test]
fn generic_fn_transform_string() {
    fns::generics::on_call_transform(|_: &String| true, |s: String| format!("mocked: {}", s));
    context::finish_building_context();

    let result = fns::generics::transform("hello".to_string());
    assert_eq!(result, "mocked: hello");
}

/// Verify that different monomorphizations of the same generic function
/// can have independent mocks registered simultaneously.
#[test]
fn generic_fn_different_types_independent_mocks() {
    // Register different mocks for transform<u32> and transform<i64>
    fns::generics::on_call_transform(|_: &u32| true, |x: u32| x + 100);
    fns::generics::on_call_transform(|_: &i64| true, |x: i64| x + 200);
    context::finish_building_context();

    // Each monomorphization should use its own mock
    assert_eq!(fns::generics::transform(5u32), 105);
    assert_eq!(fns::generics::transform(5i64), 205);
}

/// Mock a generic function with multiple trait bounds.
/// `display_clone<T: Display + Clone>(value: T) -> String`
#[test]
fn generic_fn_display_clone() {
    fns::generics::on_call_display_clone(
        |_: &i32| true,
        |x: i32| format!("display_clone mock: {}", x),
    );
    context::finish_building_context();

    let result = fns::generics::display_clone(42i32);
    assert_eq!(result, "display_clone mock: 42");
}

// ─── Generic struct methods ──────────────────────────────────────────────────

/// Mock a method on a generic struct: `Wrapper<u32>::get(&self) -> &u32`.
#[test]
fn generic_struct_wrapper_get() {
    fns::generics::Wrapper::<u32>::on_call_get(
        |_: &fns::generics::Wrapper<u32>| true,
        |_: &fns::generics::Wrapper<u32>| &99u32,
    );
    context::finish_building_context();

    let w = fns::generics::Wrapper { inner: 1u32 };
    assert_eq!(*w.get(), 99);
}

/// Mock `Wrapper<T>::into_inner(self) -> T`.
#[test]
fn generic_struct_wrapper_into_inner() {
    fns::generics::Wrapper::<String>::on_call_into_inner(
        |_: &fns::generics::Wrapper<String>| true,
        |_: fns::generics::Wrapper<String>| "mocked inner".to_string(),
    );
    context::finish_building_context();

    let w = fns::generics::Wrapper {
        inner: "real".to_string(),
    };
    assert_eq!(w.into_inner(), "mocked inner");
}

/// Mock the bounded impl method: `Wrapper<T: Display>::display(&self) -> String`.
#[test]
fn generic_struct_wrapper_display() {
    fns::generics::Wrapper::<i32>::on_call_display(
        |_: &fns::generics::Wrapper<i32>| true,
        |_: &fns::generics::Wrapper<i32>| "mocked display".to_string(),
    );
    context::finish_building_context();

    let w = fns::generics::Wrapper { inner: 42i32 };
    assert_eq!(w.display(), "mocked display");
}

// ─── Multi-parameter generics ────────────────────────────────────────────────

/// Mock `Pair<A, B>::swap(self) -> Pair<B, A>`.
#[test]
fn generic_pair_swap() {
    fns::generics::Pair::<u32, String>::on_call_swap(
        |_: &fns::generics::Pair<u32, String>| true,
        |_: fns::generics::Pair<u32, String>| fns::generics::Pair {
            first: "swapped".to_string(),
            second: 999u32,
        },
    );
    context::finish_building_context();

    let p = fns::generics::Pair {
        first: 1u32,
        second: "hello".to_string(),
    };
    let swapped = p.swap();
    assert_eq!(swapped.first, "swapped");
    assert_eq!(swapped.second, 999);
}

// ─── Bounded generics ────────────────────────────────────────────────────────

/// Mock `Bounded<T: Clone>::cloned(&self) -> T`.
#[test]
fn generic_bounded_cloned() {
    fns::generics::Bounded::<i32>::on_call_cloned(
        |_: &fns::generics::Bounded<i32>| true,
        |_: &fns::generics::Bounded<i32>| 42,
    );
    context::finish_building_context();

    let b = fns::generics::Bounded { value: 10i32 };
    assert_eq!(b.cloned(), 42);
}

// ─── Where clause generics ──────────────────────────────────────────────────

/// Mock `WhereClauseStruct<T: Debug>::debug_str(&self) -> String`.
#[test]
fn generic_where_clause_debug_str() {
    fns::generics::WhereClauseStruct::<(i32, i32)>::on_call_debug_str(
        |_: &fns::generics::WhereClauseStruct<(i32, i32)>| true,
        |_: &fns::generics::WhereClauseStruct<(i32, i32)>| "mocked debug".to_string(),
    );
    context::finish_building_context();

    let s = fns::generics::WhereClauseStruct { data: (1, 2) };
    assert_eq!(s.debug_str(), "mocked debug");
}

// ─── Trait impl on generic struct ────────────────────────────────────────────

/// Mock a concrete trait impl: `impl Converter<String> for Wrapper<u32>`.
#[test]
fn generic_trait_impl_converter() {
    fns::generics::Wrapper::<u32>::on_call_convert(
        |_: &fns::generics::Wrapper<u32>| true,
        |_: &fns::generics::Wrapper<u32>| "mocked conversion".to_string(),
    );
    context::finish_building_context();

    let w = fns::generics::Wrapper { inner: 42u32 };
    use fns::generics::Converter;
    assert_eq!(w.convert(), "mocked conversion");
}

// ─── Generic enum methods ────────────────────────────────────────────────────

/// Mock `MaybeOwned<T>::is_empty(&self) -> bool`.
#[test]
fn generic_enum_is_empty() {
    
    
    fns::generics::MaybeOwned::<i32>::on_call_is_empty(|_| true, |_| false);
    context::finish_building_context();

    // Even though this is Empty, our mock returns false
    let m: fns::generics::MaybeOwned<i32> = fns::generics::MaybeOwned::Empty;
    assert_eq!(m.is_empty(), false);
}

/// Mock `MaybeOwned<T>::unwrap(self) -> T`.
#[test]
fn generic_enum_unwrap() {
    fns::generics::MaybeOwned::<String>::on_call_unwrap(|_| true, |_| "mocked unwrap".to_string());
    context::finish_building_context();

    // Even though this is Empty, our mock returns a value instead of panicking
    let m: fns::generics::MaybeOwned<String> = fns::generics::MaybeOwned::Empty;
    assert_eq!(m.unwrap(), "mocked unwrap");
}

// ─── Instance-scoped mocks on generic structs ────────────────────────────────

/// Mock a method on a trackable generic struct instance.
/// `Tracked<T>` has a private field, so each instance gets its own mock scope.
#[test]
fn generic_instance_mock_tracked() {
    let t = fns::generics::Tracked::<u32>::new(10);

    t.on_call_get_value(|_: &fns::generics::Tracked<u32>| true, |_| &777u32);
    context::finish_building_context();

    assert_eq!(*t.get_value(), 777);
}

/// Two instances of the same generic trackable struct get independent mocks.
#[test]
fn generic_instance_two_tracked_independent() {
    let t1 = fns::generics::Tracked::<i32>::new(1);
    let t2 = fns::generics::Tracked::<i32>::new(2);

    t1.on_call_get_value(|_: &fns::generics::Tracked<i32>| true, |_| &100);
    t2.on_call_get_value(|_: &fns::generics::Tracked<i32>| true, |_| &200);
    context::finish_building_context();

    assert_eq!(*t1.get_value(), 100);
    assert_eq!(*t2.get_value(), 200);
}

// ─── Sequences with generic functions ────────────────────────────────────────

/// A sequence of mock returns for a generic function.
/// Each call to `transform<u32>` advances through the sequence.
#[test]
fn generic_fn_sequence() {
    context::new_sequence("transform_seq", 3, context::TimesModifier::Once, None).unwrap();

    fns::generics::sequence_transform::<u32>("transform_seq", 0, |_| Ok(()), |x| x + 10);
    fns::generics::sequence_transform::<u32>("transform_seq", 1, |_| Ok(()), |x| x + 20);
    fns::generics::sequence_transform::<u32>("transform_seq", 2, |_| Ok(()), |x| x + 30);

    context::finish_building_context();
    context::activate_sequence("transform_seq").unwrap();

    assert_eq!(fns::generics::transform(1u32), 11);
    assert_eq!(fns::generics::transform(1u32), 21);
    assert_eq!(fns::generics::transform(1u32), 31);
}

/// Sequence with a different monomorphization — `transform<String>`.
/// Verifies sequences work independently per concrete type.
#[test]
fn generic_fn_sequence_string() {
    context::new_sequence("str_seq", 2, context::TimesModifier::Once, None).unwrap();

    fns::generics::sequence_transform::<String>(
        "str_seq",
        0,
        |_| Ok(()),
        |_| "step_one".to_string(),
    );
    fns::generics::sequence_transform::<String>(
        "str_seq",
        1,
        |_| Ok(()),
        |_| "step_two".to_string(),
    );

    context::finish_building_context();
    context::activate_sequence("str_seq").unwrap();

    assert_eq!(fns::generics::transform("a".to_string()), "step_one");
    assert_eq!(fns::generics::transform("b".to_string()), "step_two");
}

// ─── Expect with generic functions ───────────────────────────────────────────

/// Use `expect_` to verify a generic function is called exactly once.
#[test]
fn generic_fn_expect_once() {
    fns::generics::expect_transform::<u32>(|_| Ok(()), |x| x * 2, Once, None);
    context::finish_building_context();

    assert_eq!(fns::generics::transform(5u32), 10);
    // The mock was called once — expectation satisfied.
}

// ─── Trackable enum tests ────────────────────────────────────────────────────

/// Mock a method on a trackable enum via instance-scoped dispatch.
/// `TrackedContainer` is trackable because all variants wrap `Tracked<T>`.
#[test]
fn generic_trackable_enum_describe() {
    let inner = fns::generics::Tracked::<i32>::new(42);
    let container = fns::generics::TrackedContainer::IntValue(inner);

    container.on_call_describe(
        |_: &fns::generics::TrackedContainer| true,
        |_: &fns::generics::TrackedContainer| "mocked description".to_string(),
    );
    context::finish_building_context();

    assert_eq!(container.describe(), "mocked description");
}

/// Two trackable enum instances get independent mocks.
#[test]
fn generic_trackable_enum_two_instances() {
    let c1 = fns::generics::TrackedContainer::IntValue(
        fns::generics::Tracked::<i32>::new(1),
    );
    let c2 = fns::generics::TrackedContainer::StringValue(
        fns::generics::Tracked::<String>::new("hello".into()),
    );

    c1.on_call_describe(
        |_: &fns::generics::TrackedContainer| true,
        |_: &fns::generics::TrackedContainer| "mock_c1".to_string(),
    );
    c2.on_call_describe(
        |_: &fns::generics::TrackedContainer| true,
        |_: &fns::generics::TrackedContainer| "mock_c2".to_string(),
    );
    context::finish_building_context();

    assert_eq!(c1.describe(), "mock_c1");
    assert_eq!(c2.describe(), "mock_c2");
}

// ─── Delegated trackability tests ────────────────────────────────────────────

/// All-public struct with a trackable field is itself trackable via delegation.
/// `AllPubTrackable` has only pub fields but wraps `Tracked<u32>`.
#[test]
fn delegated_trackability_all_public_struct() {
    let inner = fns::generics::Tracked::<u32>::new(10);
    let wrapper = fns::generics::AllPubTrackable::new(inner, "test".into());

    wrapper.on_call_get_label(
        |_: &fns::generics::AllPubTrackable| true,
        |_: &fns::generics::AllPubTrackable| "mocked label",
    );
    context::finish_building_context();

    assert_eq!(wrapper.get_label(), "mocked label");
}

/// Two all-public wrappers get independent mocks (each delegates to its inner Tracked's ID).
#[test]
fn delegated_trackability_two_public_wrappers() {
    let w1 = fns::generics::AllPubTrackable::new(
        fns::generics::Tracked::<u32>::new(1), "first".into(),
    );
    let w2 = fns::generics::AllPubTrackable::new(
        fns::generics::Tracked::<u32>::new(2), "second".into(),
    );

    w1.on_call_get_label(
        |_: &fns::generics::AllPubTrackable| true,
        |_: &fns::generics::AllPubTrackable| "mock_w1",
    );
    w2.on_call_get_label(
        |_: &fns::generics::AllPubTrackable| true,
        |_: &fns::generics::AllPubTrackable| "mock_w2",
    );
    context::finish_building_context();

    assert_eq!(w1.get_label(), "mock_w1");
    assert_eq!(w2.get_label(), "mock_w2");
}

/// Struct with both private fields AND a trackable field delegates to the
/// trackable field (does not create its own _adt_mock_id).
/// `MixedWrapper` has `_secret: u32` (private) and `tracked: Tracked<i32>` (trackable).
#[test]
fn delegated_trackability_mixed_private_and_trackable() {
    let inner = fns::generics::Tracked::<i32>::new(42);
    let mixed = fns::generics::MixedWrapper::new(inner);

    mixed.on_call_get_secret(
        |_: &fns::generics::MixedWrapper| true,
        |_: &fns::generics::MixedWrapper| 999u32,
    );
    context::finish_building_context();

    assert_eq!(mixed.get_secret(), 999);
}

/// Two MixedWrapper instances get independent mocks (via inner Tracked's ID).
#[test]
fn delegated_trackability_two_mixed_wrappers() {
    let m1 = fns::generics::MixedWrapper::new(fns::generics::Tracked::<i32>::new(1));
    let m2 = fns::generics::MixedWrapper::new(fns::generics::Tracked::<i32>::new(2));

    m1.on_call_get_secret(
        |_: &fns::generics::MixedWrapper| true,
        |_: &fns::generics::MixedWrapper| 100u32,
    );
    m2.on_call_get_secret(
        |_: &fns::generics::MixedWrapper| true,
        |_: &fns::generics::MixedWrapper| 200u32,
    );
    context::finish_building_context();

    assert_eq!(m1.get_secret(), 100);
    assert_eq!(m2.get_secret(), 200);
}

/// Trackable enum with generic inner type — instance-scoped mock via delegation.
#[test]
fn delegated_trackability_generic_enum() {
    let c1 = fns::generics::TrackedContainer::IntValue(
        fns::generics::Tracked::<i32>::new(10),
    );
    let c2 = fns::generics::TrackedContainer::StringValue(
        fns::generics::Tracked::<String>::new("hi".into()),
    );

    c1.on_call_describe(
        |_: &fns::generics::TrackedContainer| true,
        |_: &fns::generics::TrackedContainer| "enum_c1".to_string(),
    );
    c2.on_call_describe(
        |_: &fns::generics::TrackedContainer| true,
        |_: &fns::generics::TrackedContainer| "enum_c2".to_string(),
    );
    context::finish_building_context();

    assert_eq!(c1.describe(), "enum_c1");
    assert_eq!(c2.describe(), "enum_c2");
}
