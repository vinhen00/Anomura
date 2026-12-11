//! Compiler-independent representation of Rust types.
//!
//! This module provides two type representations following a "parse, don't validate" approach:
//!
//! - [`RawTypeRepr`] — used during AST collection (e.g., in `after_expansion`), where
//!   inferred types (`_`) may still be present. This is the "unvalidated" form.
//! - [`TypeRepr`] — the fully resolved form used in the analysis model and code generation.
//!   Has no `Inferred` variant — all types must be known. Produced by calling
//!   [`RawTypeRepr::resolve()`].
//!
//! This module has **no** dependencies on `rustc_ast` or any other compiler
//! crate — it is pure, stable Rust.

/// A generic argument in a type path.
///
/// Represents the different kinds of arguments that can appear inside `<...>` on a path:
/// `Vec<u32>`, `HashMap<'a, String, Item = i32>`, etc.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum GenericArg {
    /// A positional type argument: `u32` in `Vec<u32>`
    Type(TypeRepr),
    /// A lifetime argument: `'a` in `Foo<'a>`
    Lifetime(Lifetime),
    /// An associated type binding: `Item = u32` in `Iterator<Item = u32>`
    Binding(String, TypeRepr),
    /// An associated type bound constraint: `Item: Display + Debug` in `Iterator<Item: Display + Debug>`
    BoundConstraint(String, String),
    /// A const generic argument: `N` or `{expr}` in `Array<N>`
    Const(String),
}

impl GenericArg {
    pub fn to_source(&self) -> String {
        match self {
            GenericArg::Type(ty) => ty.to_source(),
            GenericArg::Lifetime(lt) => lt.to_source(),
            GenericArg::Binding(name, ty) => format!("{name} = {}", ty.to_source()),
            GenericArg::BoundConstraint(name, bounds) => format!("{name}: {bounds}"),
            GenericArg::Const(expr) => expr.clone(),
        }
    }
}

/// A compiler-independent representation of a Rust type.
///
/// Every variant is structured such that [`to_source`](TypeRepr::to_source)
/// always produces valid Rust syntax. Invalid states (empty paths, empty bounds,
/// etc.) are unrepresentable by construction.

/// Rust primitive types.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum PrimitiveType {
    Bool, Char, Str, Never,
    I8, I16, I32, I64, I128, Isize,
    U8, U16, U32, U64, U128, Usize,
    F32, F64,
}

impl PrimitiveType {
    pub fn to_source(&self) -> &'static str {
        match self {
            PrimitiveType::Bool => "bool", PrimitiveType::Char => "char",
            PrimitiveType::Str => "str", PrimitiveType::Never => "!",
            PrimitiveType::I8 => "i8", PrimitiveType::I16 => "i16",
            PrimitiveType::I32 => "i32", PrimitiveType::I64 => "i64",
            PrimitiveType::I128 => "i128", PrimitiveType::Isize => "isize",
            PrimitiveType::U8 => "u8", PrimitiveType::U16 => "u16",
            PrimitiveType::U32 => "u32", PrimitiveType::U64 => "u64",
            PrimitiveType::U128 => "u128", PrimitiveType::Usize => "usize",
            PrimitiveType::F32 => "f32", PrimitiveType::F64 => "f64",
        }
    }
}

/// Which Fn-family trait.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum FnTraitKind {
    Fn, FnMut, FnOnce,
}

impl FnTraitKind {
    pub fn to_source(&self) -> &'static str {
        match self {
            FnTraitKind::Fn => "Fn",
            FnTraitKind::FnMut => "FnMut",
            FnTraitKind::FnOnce => "FnOnce",
        }
    }
}

/// A module-qualified type path with separated segments.
///
/// Each segment is a separate string — no `::` splitting/joining needed.
/// E.g., `std::result::Result` → `["std", "result", "Result"]`
/// E.g., `Error` (at root) → `["Error"]`
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct TypePath {
    pub segments: Vec<String>,
}

impl TypePath {
    pub fn new(segments: Vec<String>) -> Self {
        assert!(!segments.is_empty(), "TypePath must have at least one segment");
        for (i, seg) in segments.iter().enumerate() {
            assert!(!seg.is_empty(), "path segment {} must not be empty", i);
        }
        Self { segments }
    }

    pub fn from_str(path: &str) -> Self {
        Self::new(path.split("::").map(String::from).collect())
    }

    pub fn single(name: impl Into<String>) -> Self {
        Self { segments: vec![name.into()] }
    }

    /// The last segment (the type name without module qualifiers).
    pub fn name(&self) -> &str {
        self.segments.last().unwrap()
    }

    /// The first segment (usually the crate or top-level module).
    pub fn first(&self) -> &str {
        &self.segments[0]
    }

    pub fn to_source(&self) -> String {
        self.segments.join("::")
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum TypeRepr {
    /// A primitive type: `bool`, `u32`, `str`, etc.
    Primitive(PrimitiveType),

    /// A named type path, e.g. `std::vec::Vec<T>`, `Foo`, `Error`.
    Named {
        path: TypePath,
        args: Vec<GenericArg>,
    },

    /// A reference type: `&'a mut T`.
    Reference {
        lifetime: Option<Lifetime>,
        mutable: bool,
        inner: Box<TypeRepr>,
    },

    /// A tuple type, e.g. `(A, B, C)`. An empty vec represents the unit type `()`.
    Tuple(Vec<TypeRepr>),

    /// A slice type: `[T]`.
    Slice(Box<TypeRepr>),

    /// An array type: `[T; N]`.
    Array {
        element: Box<TypeRepr>,
        length: ArrayLength,
    },

    /// A raw pointer: `*const T` or `*mut T`.
    RawPointer {
        mutable: bool,
        inner: Box<TypeRepr>,
    },

    /// A function pointer: `unsafe extern "C" fn(A, B) -> R`.
    FnPointer {
        params: Vec<TypeRepr>,
        return_type: Box<TypeRepr>,
        is_unsafe: bool,
        abi: Option<Abi>,
    },

    /// A Fn-family trait bound used in dyn/impl contexts: `Fn(A, B) -> C`.
    FnTrait {
        kind: FnTraitKind,
        params: Vec<TypeRepr>,
        return_type: Box<TypeRepr>,
    },

    /// A trait object: `dyn Bound1 + Bound2 + 'a`.
    ///
    /// `first_bound` guarantees at least one trait bound exists.
    DynTrait {
        first_bound: Box<TypeRepr>,
        additional_bounds: Vec<TypeRepr>,
        lifetime: Option<Lifetime>,
    },

    /// An `impl Trait` type: `impl Bound1 + Bound2`.
    ///
    /// `first_bound` guarantees at least one bound exists.
    ImplTrait {
        first_bound: Box<TypeRepr>,
        additional_bounds: Vec<TypeRepr>,
    },

    /// The `Self` type.
    SelfType,

    /// A type projection: `<SelfType as Trait<Args>>::AssocName`.
    Projection {
        self_ty: Box<TypeRepr>,
        trait_path: TypePath,
        trait_args: Vec<GenericArg>,
        assoc_name: String,
    },
}

/// A non-empty lifetime name (e.g., `"a"` for `'a`, `"static"` for `'static`).
/// Stored without the leading `'`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Lifetime(String);

impl Lifetime {
    /// Create a new lifetime. Panics if `name` is empty.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(!name.is_empty(), "lifetime name must not be empty");
        Self(name)
    }

    /// The lifetime name without the leading `'`.
    pub fn name(&self) -> &str {
        &self.0
    }

    /// Formats as `'name`.
    pub fn to_source(&self) -> String {
        format!("'{}", self.0)
    }
}

/// A non-empty array length expression.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ArrayLength(String);

impl ArrayLength {
    /// Create a new array length. Panics if `expr` is empty.
    pub fn new(expr: impl Into<String>) -> Self {
        let expr = expr.into();
        assert!(!expr.is_empty(), "array length expression must not be empty");
        Self(expr)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A non-empty ABI string (e.g., `"C"`, `"system"`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Abi(String);

impl Abi {
    /// Create a new ABI. Panics if `abi` is empty.
    pub fn new(abi: impl Into<String>) -> Self {
        let abi = abi.into();
        assert!(!abi.is_empty(), "ABI string must not be empty");
        Self(abi)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TypeRepr {
    /// Convert this type representation to valid Rust source code.
    pub fn to_source(&self) -> String {
        match self {
            TypeRepr::Primitive(prim) => prim.to_source().to_string(),

            TypeRepr::Named { path, args } => {
                let path_str = path.to_source();
                if args.is_empty() {
                    path_str
                } else {
                    let arg_strs: Vec<String> = args.iter().map(|a| a.to_source()).collect();
                    format!("{}<{}>", path_str, arg_strs.join(", "))
                }
            }

            TypeRepr::Reference {
                lifetime,
                mutable,
                inner,
            } => {
                let mut s = String::from("&");
                if let Some(lt) = lifetime {
                    s.push_str(&lt.to_source());
                    s.push(' ');
                }
                if *mutable {
                    s.push_str("mut ");
                }
                // Parenthesize `dyn Trait + bounds` to avoid ambiguous `+` in type position
                let needs_parens = matches!(inner.as_ref(),
                    TypeRepr::DynTrait { additional_bounds, lifetime: lt, .. }
                    if !additional_bounds.is_empty() || lt.is_some()
                );
                if needs_parens {
                    s.push('(');
                    s.push_str(&inner.to_source());
                    s.push(')');
                } else {
                    s.push_str(&inner.to_source());
                }
                s
            }

            TypeRepr::Tuple(elements) => {
                if elements.is_empty() {
                    "()".to_string()
                } else if elements.len() == 1 {
                    format!("({},)", elements[0].to_source())
                } else {
                    let inner: Vec<String> = elements.iter().map(|e| e.to_source()).collect();
                    format!("({})", inner.join(", "))
                }
            }

            TypeRepr::Slice(inner) => {
                format!("[{}]", inner.to_source())
            }

            TypeRepr::Array { element, length } => {
                format!("[{}; {}]", element.to_source(), length.as_str())
            }

            TypeRepr::RawPointer { mutable, inner } => {
                if *mutable {
                    format!("*mut {}", inner.to_source())
                } else {
                    format!("*const {}", inner.to_source())
                }
            }

            TypeRepr::FnPointer {
                params,
                return_type,
                is_unsafe,
                abi,
            } => {
                let mut s = String::new();
                if *is_unsafe {
                    s.push_str("unsafe ");
                }
                if let Some(abi_val) = abi {
                    s.push_str(&format!("extern \"{}\" ", abi_val.as_str()));
                }
                let param_list: Vec<String> = params.iter().map(|p| p.to_source()).collect();
                s.push_str(&format!("fn({})", param_list.join(", ")));
                if !return_type.is_unit() {
                    s.push_str(&format!(" -> {}", return_type.to_source()));
                }
                s
            }

            TypeRepr::FnTrait { kind, params, return_type } => {
                let param_list: Vec<String> = params.iter().map(|p| p.to_source()).collect();
                let mut s = format!("{}({})", kind.to_source(), param_list.join(", "));
                if !return_type.is_unit() {
                    s.push_str(&format!(" -> {}", return_type.to_source()));
                }
                s
            }

            TypeRepr::DynTrait { first_bound, additional_bounds, lifetime } => {
                let mut parts = vec![first_bound.to_source()];
                for b in additional_bounds {
                    parts.push(b.to_source());
                }
                if let Some(lt) = lifetime {
                    parts.push(lt.to_source());
                }
                format!("dyn {}", parts.join(" + "))
            }

            TypeRepr::ImplTrait { first_bound, additional_bounds } => {
                let mut parts = vec![first_bound.to_source()];
                for b in additional_bounds {
                    parts.push(b.to_source());
                }
                // Parenthesize when there are multiple bounds to avoid
                // ambiguous `+` in nested positions (e.g., inside Fn return types)
                if additional_bounds.is_empty() {
                    format!("impl {}", parts.join(" + "))
                } else {
                    format!("(impl {})", parts.join(" + "))
                }
            }

            TypeRepr::SelfType => "Self".to_string(),

            TypeRepr::Projection { self_ty, trait_path, trait_args, assoc_name } => {
                let trait_str = if trait_args.is_empty() {
                    trait_path.to_source()
                } else {
                    let arg_strs: Vec<String> = trait_args.iter().map(|a| a.to_source()).collect();
                    format!("{}<{}>", trait_path.to_source(), arg_strs.join(", "))
                };
                format!("<{} as {}>::{}", self_ty.to_source(), trait_str, assoc_name)
            }
        }
    }

    /// Create the unit type `()`.
    pub fn unit() -> Self {
        TypeRepr::Tuple(vec![])
    }

    /// Returns `true` if this type is the unit type `()`.
    pub fn is_unit(&self) -> bool {
        matches!(self, TypeRepr::Tuple(elements) if elements.is_empty())
    }

    /// Convenience constructor for a single-segment path with no generics.
    ///
    /// Convenience constructor for tests only. Use `TypeRepr::Named` or
    /// `TypeRepr::Primitive` directly in production code.
    ///
    /// Panics if `name` is empty.
    #[cfg(test)]
    pub(crate) fn simple(name: &str) -> Self {
        assert!(!name.is_empty(), "type name must not be empty");
        TypeRepr::Named {
            path: TypePath::single(name),
            args: vec![],
        }
    }

    /// Convenience constructor for a path with generic type parameters.
    ///
    /// `segments` must be non-empty. Panics if empty.
    /// The `generics` are wrapped as [`GenericArg::Type`] for backward compatibility.
    pub fn with_generics(segments: Vec<String>, generics: Vec<TypeRepr>) -> Self {
        assert!(!segments.is_empty(), "path segments must not be empty");
        TypeRepr::Named {
            path: TypePath::new(segments),
            args: generics.into_iter().map(GenericArg::Type).collect(),
        }
    }

    /// Constructor for a path with full generic arguments (types, lifetimes, bindings).
    pub fn with_args(segments: Vec<String>, args: Vec<GenericArg>) -> Self {
        assert!(!segments.is_empty(), "path segments must not be empty");
        TypeRepr::Named {
            path: TypePath::new(segments),
            args,
        }
    }

    /// Returns all path segments as a collected Vec (convenience for iteration).
    pub fn path_segments(&self) -> Option<Vec<&str>> {
        match self {
            TypeRepr::Named { path, .. } => {
                Some(path.segments.iter().map(|s| s.as_str()).collect())
            }
            _ => None,
        }
    }

    /// Returns true if this type contains any reference (`&T`, `&mut T`) or slice (`[T]`)
    /// at any depth. Used to detect when closures return borrowed data.
    pub fn contains_reference(&self) -> bool {
        match self {
            TypeRepr::Reference { .. } => true,
            TypeRepr::Slice(_) => true,
            TypeRepr::Named { args, .. } => {
                args.iter().any(|a| matches!(a, GenericArg::Type(inner) if inner.contains_reference()))
            }
            TypeRepr::Tuple(elements) => elements.iter().any(|e| e.contains_reference()),
            TypeRepr::Array { element, .. } => element.contains_reference(),
            TypeRepr::RawPointer { inner, .. } => inner.contains_reference(),
            TypeRepr::FnPointer { params, return_type, .. } => {
                params.iter().any(|p| p.contains_reference()) || return_type.contains_reference()
            }
            TypeRepr::FnTrait { params, return_type, .. } => {
                params.iter().any(|p| p.contains_reference()) || return_type.contains_reference()
            }
            TypeRepr::DynTrait { first_bound, additional_bounds, .. } => {
                first_bound.contains_reference() || additional_bounds.iter().any(|b| b.contains_reference())
            }
            TypeRepr::ImplTrait { first_bound, additional_bounds } => {
                first_bound.contains_reference() || additional_bounds.iter().any(|b| b.contains_reference())
            }
            TypeRepr::Projection { self_ty, .. } => self_ty.contains_reference(),
            _ => false,
        }
    }

    /// Returns true if this type contains any anonymous lifetime `'_` at any depth.
    pub fn contains_anonymous_lifetime(&self) -> bool {
        match self {
            TypeRepr::Reference { lifetime, inner, .. } => {
                (lifetime.as_ref().map_or(false, |lt| lt.to_source() == "'_")) || inner.contains_anonymous_lifetime()
            }
            TypeRepr::Named { args, .. } => {
                args.iter().any(|a| match a {
                    GenericArg::Lifetime(lt) => lt.to_source() == "'_",
                    GenericArg::Type(inner) => inner.contains_anonymous_lifetime(),
                    _ => false,
                })
            }
            TypeRepr::Tuple(elements) => elements.iter().any(|e| e.contains_anonymous_lifetime()),
            TypeRepr::Slice(inner) => inner.contains_anonymous_lifetime(),
            TypeRepr::Array { element, .. } => element.contains_anonymous_lifetime(),
            _ => false,
        }
    }

    /// Replace bare reference lifetimes (None) and anonymous `'_` lifetime args
    /// with the given lifetime name. Returns a new TypeRepr.
    pub fn with_lifetime_replacing_anonymous(&self, lt_name: &str) -> TypeRepr {
        match self {
            TypeRepr::Reference { lifetime, mutable, inner } => {
                let new_lt = if lifetime.is_none() || lifetime.as_ref().map_or(false, |lt| lt.to_source() == "'_") {
                    Some(Lifetime::new(lt_name))
                } else {
                    lifetime.clone()
                };
                TypeRepr::Reference {
                    lifetime: new_lt,
                    mutable: *mutable,
                    inner: Box::new(inner.with_lifetime_replacing_anonymous(lt_name)),
                }
            }
            TypeRepr::Named { path, args } => {
                let new_args = args.iter().map(|a| match a {
                    GenericArg::Lifetime(lt) if lt.to_source() == "'_" => {
                        GenericArg::Lifetime(Lifetime::new(lt_name))
                    }
                    GenericArg::Type(inner) => {
                        GenericArg::Type(inner.with_lifetime_replacing_anonymous(lt_name))
                    }
                    other => other.clone(),
                }).collect();
                TypeRepr::Named { path: path.clone(), args: new_args }
            }
            TypeRepr::Tuple(elements) => {
                TypeRepr::Tuple(elements.iter().map(|e| e.with_lifetime_replacing_anonymous(lt_name)).collect())
            }
            TypeRepr::Slice(inner) => {
                TypeRepr::Slice(Box::new(inner.with_lifetime_replacing_anonymous(lt_name)))
            }
            TypeRepr::Array { element, length } => {
                TypeRepr::Array {
                    element: Box::new(element.with_lifetime_replacing_anonymous(lt_name)),
                    length: length.clone(),
                }
            }
            TypeRepr::DynTrait { first_bound, additional_bounds, lifetime } => {
                TypeRepr::DynTrait {
                    first_bound: Box::new(first_bound.with_lifetime_replacing_anonymous(lt_name)),
                    additional_bounds: additional_bounds.iter().map(|b| b.with_lifetime_replacing_anonymous(lt_name)).collect(),
                    lifetime: lifetime.clone(),
                }
            }
            TypeRepr::Projection { self_ty, trait_path, trait_args, assoc_name } => {
                TypeRepr::Projection {
                    self_ty: Box::new(self_ty.with_lifetime_replacing_anonymous(lt_name)),
                    trait_path: trait_path.clone(),
                    trait_args: trait_args.iter().map(|a| match a {
                        GenericArg::Type(inner) => GenericArg::Type(inner.with_lifetime_replacing_anonymous(lt_name)),
                        other => other.clone(),
                    }).collect(),
                    assoc_name: assoc_name.clone(),
                }
            }
            other => other.clone(),
        }
    }
}

/// A raw generic argument used during AST collection, before full resolution.
///
/// Unlike [`GenericArg`], this includes an `Inferred` variant for `_` arguments.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum RawGenericArg {
    Type(RawTypeRepr),
    Lifetime(Lifetime),
    Binding(String, RawTypeRepr),
    BoundConstraint(String, String),
    Const(String),
    /// An inferred generic argument
    Inferred,
}

impl RawGenericArg {
    pub fn resolve(self) -> Result<GenericArg, UnresolvedTypeError> {
        match self {
            RawGenericArg::Type(ty) => Ok(GenericArg::Type(ty.resolve()?)),
            RawGenericArg::Lifetime(lt) => Ok(GenericArg::Lifetime(lt)),
            RawGenericArg::Binding(name, ty) => Ok(GenericArg::Binding(name, ty.resolve()?)),
            RawGenericArg::BoundConstraint(name, bounds) => Ok(GenericArg::BoundConstraint(name, bounds)),
            RawGenericArg::Const(expr) => Ok(GenericArg::Const(expr)),
            RawGenericArg::Inferred => Err(UnresolvedTypeError {
                message: "encountered inferred generic argument".to_string(),
            }),
        }
    }
}

/// A type representation used during AST collection, before full resolution.
///
/// Unlike [`TypeRepr`], this includes an `Inferred` variant for `_` types that
/// haven't been resolved yet. Call [`resolve()`](RawTypeRepr::resolve) to convert
/// to a [`TypeRepr`], which will fail if any `Inferred` types remain.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum RawTypeRepr {
    Path {
        first: String,
        rest: Vec<String>,
        args: Vec<RawGenericArg>,
    },
    Reference {
        lifetime: Option<Lifetime>,
        mutable: bool,
        inner: Box<RawTypeRepr>,
    },
    Tuple(Vec<RawTypeRepr>),
    Slice(Box<RawTypeRepr>),
    Array {
        element: Box<RawTypeRepr>,
        length: ArrayLength,
    },
    RawPointer {
        mutable: bool,
        inner: Box<RawTypeRepr>,
    },
    FnPointer {
        params: Vec<RawTypeRepr>,
        return_type: Box<RawTypeRepr>,
        is_unsafe: bool,
        abi: Option<Abi>,
    },
    DynTrait {
        first_bound: Box<RawTypeRepr>,
        additional_bounds: Vec<RawTypeRepr>,
        lifetime: Option<Lifetime>,
    },
    ImplTrait {
        first_bound: Box<RawTypeRepr>,
        additional_bounds: Vec<RawTypeRepr>,
    },
    Never,
    /// An inferred type (`_`). Must be resolved before the type can be used
    /// in the analysis model.
    Inferred,
    SelfType,
}

/// Error returned when [`RawTypeRepr::resolve()`] encounters an unresolved `Inferred` type.
#[derive(Debug, Clone)]
pub struct UnresolvedTypeError {
    pub message: String,
}

impl std::fmt::Display for UnresolvedTypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unresolved inferred type: {}", self.message)
    }
}

impl RawTypeRepr {
    /// Convert to a fully resolved [`TypeRepr`].
    ///
    /// Returns `Err` if any `Inferred` variant is found in the type tree.
    pub fn resolve(self) -> Result<TypeRepr, UnresolvedTypeError> {
        match self {
            RawTypeRepr::Path { first, rest, args } => {
                let resolved_args = args
                    .into_iter()
                    .map(|a| a.resolve())
                    .collect::<Result<Vec<_>, _>>()?;
                let mut segments = vec![first];
                segments.extend(rest);
                Ok(TypeRepr::Named {
                    path: TypePath::new(segments),
                    args: resolved_args,
                })
            }
            RawTypeRepr::Reference { lifetime, mutable, inner } => {
                Ok(TypeRepr::Reference {
                    lifetime,
                    mutable,
                    inner: Box::new(inner.resolve()?),
                })
            }
            RawTypeRepr::Tuple(elements) => {
                let resolved = elements
                    .into_iter()
                    .map(|e| e.resolve())
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(TypeRepr::Tuple(resolved))
            }
            RawTypeRepr::Slice(inner) => {
                Ok(TypeRepr::Slice(Box::new(inner.resolve()?)))
            }
            RawTypeRepr::Array { element, length } => {
                Ok(TypeRepr::Array {
                    element: Box::new(element.resolve()?),
                    length,
                })
            }
            RawTypeRepr::RawPointer { mutable, inner } => {
                Ok(TypeRepr::RawPointer {
                    mutable,
                    inner: Box::new(inner.resolve()?),
                })
            }
            RawTypeRepr::FnPointer { params, return_type, is_unsafe, abi } => {
                let resolved_params = params
                    .into_iter()
                    .map(|p| p.resolve())
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(TypeRepr::FnPointer {
                    params: resolved_params,
                    return_type: Box::new(return_type.resolve()?),
                    is_unsafe,
                    abi,
                })
            }
            RawTypeRepr::DynTrait { first_bound, additional_bounds, lifetime } => {
                let resolved_additional = additional_bounds
                    .into_iter()
                    .map(|b| b.resolve())
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(TypeRepr::DynTrait {
                    first_bound: Box::new(first_bound.resolve()?),
                    additional_bounds: resolved_additional,
                    lifetime,
                })
            }
            RawTypeRepr::ImplTrait { first_bound, additional_bounds } => {
                let resolved_additional = additional_bounds
                    .into_iter()
                    .map(|b| b.resolve())
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(TypeRepr::ImplTrait {
                    first_bound: Box::new(first_bound.resolve()?),
                    additional_bounds: resolved_additional,
                })
            }
            RawTypeRepr::Never => Ok(TypeRepr::Primitive(PrimitiveType::Never)),
            RawTypeRepr::Inferred => Err(UnresolvedTypeError {
                message: "encountered `_` type that was not resolved during analysis".to_string(),
            }),
            RawTypeRepr::SelfType => Ok(TypeRepr::SelfType),
        }
    }

    /// Convenience: convert to source string (for debugging during collection).
    pub fn to_source(&self) -> String {
        match self {
            RawTypeRepr::Inferred => "_".to_string(),
            other => {
                match other.clone().resolve() {
                    Ok(resolved) => resolved.to_source(),
                    Err(_) => "<unresolved>".to_string(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_path() {
        assert_eq!(TypeRepr::simple("u32").to_source(), "u32");
    }

    #[test]
    fn multi_segment_path() {
        let ty = TypeRepr::with_generics(
            vec!["std".into(), "vec".into(), "Vec".into()],
            vec![TypeRepr::simple("u32")],
        );
        assert_eq!(ty.to_source(), "std::vec::Vec<u32>");
    }

    #[test]
    fn with_generics_constructor() {
        let ty = TypeRepr::with_generics(
            vec!["Option".into()],
            vec![TypeRepr::simple("String")],
        );
        assert_eq!(ty.to_source(), "Option<String>");
    }

    #[test]
    fn reference_immutable() {
        let ty = TypeRepr::Reference {
            lifetime: None,
            mutable: false,
            inner: Box::new(TypeRepr::simple("str")),
        };
        assert_eq!(ty.to_source(), "&str");
    }

    #[test]
    fn reference_mutable_with_lifetime() {
        let ty = TypeRepr::Reference {
            lifetime: Some(Lifetime::new("a")),
            mutable: true,
            inner: Box::new(TypeRepr::simple("u8")),
        };
        assert_eq!(ty.to_source(), "&'a mut u8");
    }

    #[test]
    fn unit_type() {
        assert_eq!(TypeRepr::unit().to_source(), "()");
        assert!(TypeRepr::unit().is_unit());
    }

    #[test]
    fn non_unit_is_not_unit() {
        assert!(!TypeRepr::simple("u32").is_unit());
    }

    #[test]
    fn single_element_tuple() {
        let ty = TypeRepr::Tuple(vec![TypeRepr::simple("u32")]);
        assert_eq!(ty.to_source(), "(u32,)");
    }

    #[test]
    fn multi_element_tuple() {
        let ty = TypeRepr::Tuple(vec![
            TypeRepr::simple("u32"),
            TypeRepr::simple("String"),
            TypeRepr::simple("bool"),
        ]);
        assert_eq!(ty.to_source(), "(u32, String, bool)");
    }

    #[test]
    fn slice_type() {
        let ty = TypeRepr::Slice(Box::new(TypeRepr::simple("u8")));
        assert_eq!(ty.to_source(), "[u8]");
    }

    #[test]
    fn array_type() {
        let ty = TypeRepr::Array {
            element: Box::new(TypeRepr::simple("u8")),
            length: ArrayLength::new("16"),
        };
        assert_eq!(ty.to_source(), "[u8; 16]");
    }

    #[test]
    fn raw_pointer_const() {
        let ty = TypeRepr::RawPointer {
            mutable: false,
            inner: Box::new(TypeRepr::simple("u8")),
        };
        assert_eq!(ty.to_source(), "*const u8");
    }

    #[test]
    fn raw_pointer_mut() {
        let ty = TypeRepr::RawPointer {
            mutable: true,
            inner: Box::new(TypeRepr::simple("u8")),
        };
        assert_eq!(ty.to_source(), "*mut u8");
    }

    #[test]
    fn fn_pointer_simple() {
        let ty = TypeRepr::FnPointer {
            params: vec![TypeRepr::simple("u32")],
            return_type: Box::new(TypeRepr::simple("bool")),
            is_unsafe: false,
            abi: None,
        };
        assert_eq!(ty.to_source(), "fn(u32) -> bool");
    }

    #[test]
    fn fn_pointer_unit_return() {
        let ty = TypeRepr::FnPointer {
            params: vec![TypeRepr::simple("u32")],
            return_type: Box::new(TypeRepr::unit()),
            is_unsafe: false,
            abi: None,
        };
        assert_eq!(ty.to_source(), "fn(u32)");
    }

    #[test]
    fn fn_pointer_unsafe_extern() {
        let ty = TypeRepr::FnPointer {
            params: vec![TypeRepr::simple("i32"), TypeRepr::simple("i32")],
            return_type: Box::new(TypeRepr::simple("i32")),
            is_unsafe: true,
            abi: Some(Abi::new("C")),
        };
        assert_eq!(ty.to_source(), "unsafe extern \"C\" fn(i32, i32) -> i32");
    }

    #[test]
    fn dyn_trait() {
        let ty = TypeRepr::DynTrait {
            first_bound: Box::new(TypeRepr::simple("Display")),
            additional_bounds: vec![TypeRepr::simple("Send")],
            lifetime: Some(Lifetime::new("a")),
        };
        assert_eq!(ty.to_source(), "dyn Display + Send + 'a");
    }

    #[test]
    fn dyn_trait_single_bound() {
        let ty = TypeRepr::DynTrait {
            first_bound: Box::new(TypeRepr::simple("Iterator")),
            additional_bounds: vec![],
            lifetime: None,
        };
        assert_eq!(ty.to_source(), "dyn Iterator");
    }

    #[test]
    fn impl_trait() {
        let ty = TypeRepr::ImplTrait {
            first_bound: Box::new(TypeRepr::simple("Iterator")),
            additional_bounds: vec![],
        };
        assert_eq!(ty.to_source(), "impl Iterator");
    }

    #[test]
    fn never_type() {
        assert_eq!(TypeRepr::Primitive(PrimitiveType::Never).to_source(), "!");
    }

    #[test]
    fn self_type() {
        assert_eq!(TypeRepr::SelfType.to_source(), "Self");
    }

    #[test]
    fn nested_generics() {
        let ty = TypeRepr::with_generics(
            vec!["Option".into()],
            vec![TypeRepr::with_generics(
                vec!["Vec".into()],
                vec![TypeRepr::Reference {
                    lifetime: Some(Lifetime::new("a")),
                    mutable: false,
                    inner: Box::new(TypeRepr::simple("str")),
                }],
            )],
        );
        assert_eq!(ty.to_source(), "Option<Vec<&'a str>>");
    }

    #[test]
    fn path_segments() {
        let ty = TypeRepr::with_generics(
            vec!["std".into(), "vec".into(), "Vec".into()],
            vec![],
        );
        assert_eq!(ty.path_segments(), Some(vec!["std", "vec", "Vec"]));
    }

    #[test]
    fn path_segments_single() {
        let ty = TypeRepr::simple("u32");
        assert_eq!(ty.path_segments(), Some(vec!["u32"]));
    }

    #[test]
    fn path_segments_non_path() {
        assert_eq!(TypeRepr::Primitive(PrimitiveType::Never).path_segments(), None);
    }

    // --- GenericArg tests ---

    #[test]
    fn path_with_binding() {
        let ty = TypeRepr::with_args(
            vec!["Iterator".into()],
            vec![GenericArg::Binding("Item".into(), TypeRepr::simple("u32"))],
        );
        assert_eq!(ty.to_source(), "Iterator<Item = u32>");
    }

    #[test]
    fn path_with_mixed_args() {
        let ty = TypeRepr::with_args(
            vec!["Foo".into()],
            vec![
                GenericArg::Lifetime(Lifetime::new("a")),
                GenericArg::Type(TypeRepr::simple("T")),
                GenericArg::Binding("Output".into(), TypeRepr::simple("bool")),
            ],
        );
        assert_eq!(ty.to_source(), "Foo<'a, T, Output = bool>");
    }

    // --- Newtype validation tests ---

    #[test]
    #[should_panic(expected = "type name must not be empty")]
    fn simple_empty_name_panics() {
        TypeRepr::simple("");
    }

    #[test]
    #[should_panic(expected = "path segments must not be empty")]
    fn with_generics_empty_segments_panics() {
        TypeRepr::with_generics(vec![], vec![]);
    }

    #[test]
    #[should_panic(expected = "path segment 0 must not be empty")]
    fn with_generics_empty_first_segment_panics() {
        TypeRepr::with_generics(vec!["".into()], vec![]);
    }

    #[test]
    #[should_panic(expected = "lifetime name must not be empty")]
    fn empty_lifetime_panics() {
        Lifetime::new("");
    }

    #[test]
    #[should_panic(expected = "array length expression must not be empty")]
    fn empty_array_length_panics() {
        ArrayLength::new("");
    }

    #[test]
    #[should_panic(expected = "ABI string must not be empty")]
    fn empty_abi_panics() {
        Abi::new("");
    }

    // --- RawTypeRepr tests ---

    #[test]
    fn raw_resolve_simple() {
        let raw = RawTypeRepr::Path {
            first: "u32".into(),
            rest: vec![],
            args: vec![],
        };
        let resolved = raw.resolve().unwrap();
        assert_eq!(resolved.to_source(), "u32");
    }

    #[test]
    fn raw_resolve_inferred_fails() {
        let raw = RawTypeRepr::Inferred;
        assert!(raw.resolve().is_err());
    }

    #[test]
    fn raw_resolve_nested_inferred_fails() {
        let raw = RawTypeRepr::Reference {
            lifetime: None,
            mutable: false,
            inner: Box::new(RawTypeRepr::Inferred),
        };
        assert!(raw.resolve().is_err());
    }

    #[test]
    fn raw_resolve_complex() {
        let raw = RawTypeRepr::FnPointer {
            params: vec![
                RawTypeRepr::Path { first: "u32".into(), rest: vec![], args: vec![] },
            ],
            return_type: Box::new(RawTypeRepr::Path {
                first: "bool".into(),
                rest: vec![],
                args: vec![],
            }),
            is_unsafe: false,
            abi: None,
        };
        let resolved = raw.resolve().unwrap();
        assert_eq!(resolved.to_source(), "fn(u32) -> bool");
    }

    #[test]
    fn raw_inferred_to_source() {
        assert_eq!(RawTypeRepr::Inferred.to_source(), "_");
    }
}
