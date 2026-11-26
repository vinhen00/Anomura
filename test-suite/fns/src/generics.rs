//! Generic definitions for testing the mock code generation pipeline.
//!
//! Each item here exercises a specific generics feature to verify that
//! the analysis pass collects it correctly and the code generator
//! reproduces it faithfully.

// ─── Generic free functions ──────────────────────────────────────────────────

/// Generic function with a single trait bound.
pub fn transform<T: Clone>(value: T) -> T {
    value.clone()
}

/// Generic function with multiple bounds.
pub fn display_clone<T: std::fmt::Display + Clone>(value: T) -> String {
    format!("{}", value.clone())
}

// ─── Generic structs ─────────────────────────────────────────────────────────

/// Generic struct with a single type parameter.
pub struct Wrapper<T> {
    pub inner: T,
}

impl<T> Wrapper<T> {
    pub fn new(inner: T) -> Self {
        Wrapper { inner }
    }

    pub fn get(&self) -> &T {
        &self.inner
    }

    pub fn into_inner(self) -> T {
        self.inner
    }
}

/// Bounded impl — only available when T: Display.
impl<T: std::fmt::Display> Wrapper<T> {
    pub fn display(&self) -> String {
        format!("{}", self.inner)
    }
}

/// Struct with multiple generic parameters.
pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}

impl<A, B> Pair<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Pair { first, second }
    }

    pub fn swap(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

/// Struct with an inline trait bound on the type parameter.
pub struct Bounded<T: Clone> {
    pub value: T,
}

impl<T: Clone> Bounded<T> {
    pub fn new(value: T) -> Self {
        Bounded { value }
    }

    pub fn cloned(&self) -> T {
        self.value.clone()
    }
}

/// Struct with a where clause.
pub struct WhereClauseStruct<T>
where
    T: std::fmt::Debug,
{
    pub data: T,
}

impl<T> WhereClauseStruct<T>
where
    T: std::fmt::Debug,
{
    pub fn new(data: T) -> Self {
        WhereClauseStruct { data }
    }

    pub fn debug_str(&self) -> String {
        format!("{:?}", self.data)
    }
}

/// Generic struct with a private field — trackable for instance-scoped mocking.
#[derive(Debug, Default)]
pub struct Tracked<T: Default> {
    pub value: T,
    _internal: u32,
}

impl<T: Default> Tracked<T> {
    pub fn new(value: T) -> Self {
        Tracked { value, _internal: 0 }
    }

    pub fn get_value(&self) -> &T {
        &self.value
    }

    pub fn take(self) -> T {
        self.value
    }
}

// ─── Generic enums ───────────────────────────────────────────────────────────

/// Enum with a generic type parameter (tuple variants).
pub enum MaybeOwned<T> {
    Owned(T),
    Empty,
}

impl<T> MaybeOwned<T> {
    pub fn is_empty(&self) -> bool {
        matches!(self, MaybeOwned::Empty)
    }

    pub fn unwrap(self) -> T {
        match self {
            MaybeOwned::Owned(v) => v,
            MaybeOwned::Empty => panic!("called unwrap on Empty"),
        }
    }
}

/// Enum with struct-like variants (tests C6 variant kind fix).
pub enum TypedResult<T, E> {
    Ok { value: T },
    Err { error: E },
    Unknown,
}

// ─── Generic traits ──────────────────────────────────────────────────────────

/// Generic trait with a type parameter.
pub trait Converter<T> {
    fn convert(&self) -> T;
}

impl Converter<String> for Wrapper<u32> {
    fn convert(&self) -> String {
        self.inner.to_string()
    }
}

/// Trait with a lifetime parameter.
pub trait BorrowView<'a> {
    fn view(&'a self) -> &'a str;
}

/// Trait with a supertrait.
pub trait Named: std::fmt::Display {
    fn name(&self) -> &str;
}

// ─── Trackable enums ─────────────────────────────────────────────────────────

/// All-public struct wrapping a trackable struct.
/// Trackable via delegation — no private fields, but `inner` is trackable.
pub struct AllPubTrackable {
    pub inner: Tracked<u32>,
    pub label: String,
}

impl AllPubTrackable {
    pub fn new(inner: Tracked<u32>, label: String) -> Self {
        AllPubTrackable { inner, label }
    }

    pub fn get_label(&self) -> &str {
        &self.label
    }
}

/// Struct with a private field AND a trackable field.
/// Should delegate to the trackable field (not use its own _adt_mock_id).
#[derive(Debug, Default)]
pub struct MixedWrapper {
    pub tracked: Tracked<i32>,
    _secret: u32,
}

impl MixedWrapper {
    pub fn new(tracked: Tracked<i32>) -> Self {
        MixedWrapper { tracked, _secret: 0 }
    }

    pub fn get_secret(&self) -> u32 {
        self._secret
    }
}

/// An enum where every variant wraps a trackable struct (`Tracked<T>`).
/// This makes the enum itself trackable — its `adt_mock_id()` delegates
/// to whichever `Tracked<T>` instance the active variant contains.
pub enum TrackedContainer {
    IntValue(Tracked<i32>),
    StringValue(Tracked<String>),
}

impl TrackedContainer {
    pub fn describe(&self) -> String {
        match self {
            TrackedContainer::IntValue(t) => format!("int: {}", t.value),
            TrackedContainer::StringValue(t) => format!("string: {}", t.value),
        }
    }

    pub fn into_i32(self) -> Option<i32> {
        match self {
            TrackedContainer::IntValue(t) => Some(t.value),
            _ => None,
        }
    }
}
