//! Code generator for `mock_crate!` — generates Rust source strings from `CrateApiModel`
//! that implement the full mock infrastructure.
//!
//! The generated code is parsed back into AST items using `rustc_parse` and injected
//! into the target crate's AST within the same compiler session.

use crate::crate_api::*;
use crate::generics_model::{GenericParam, GenericParams, Receiver};
use crate::type_repr::{TypeRepr, GenericArg};

/// If the return type is `impl Future<Output = T>` (from async fn desugaring),
/// extract and return `T`. This avoids emitting `impl Trait` in positions where
/// it's illegal (run_mock turbofish, Fn closure return types).
/// Returns `(effective_return_type_source, is_async)`.
fn unwrap_impl_future(ty: &TypeRepr) -> (String, bool) {
    if let TypeRepr::ImplTrait { first_bound, .. } = ty {
        if let TypeRepr::Named { path, args } = first_bound.as_ref() {
            if path.to_source().ends_with("Future") {
                for arg in args {
                    if let GenericArg::Binding(name, inner_ty) = arg {
                        if name == "Output" {
                            return (inner_ty.to_source(), true);
                        }
                    }
                }
            }
        }
    }
    (ty.to_source(), false)
}

/// Generate a Rust expression that produces a type suffix string from generic type params.
/// Returns empty string if no type params. Otherwise returns something like:
/// `format!("_{}", std::any::type_name::<T>())`
fn gen_type_suffix_expr(generics: &GenericParams) -> String {
    let type_params: Vec<&str> = generics
        .params
        .iter()
        .filter_map(|p| {
            if let GenericParam::Type(tp) = p {
                Some(tp.name.as_str())
            } else {
                None
            }
        })
        .collect();

    if type_params.is_empty() {
        String::new()
    } else {
        let placeholders: Vec<&str> = type_params.iter().map(|_| "{}").collect();
        let calls: Vec<String> = type_params
            .iter()
            .map(|name| format!("std::any::type_name::<{name}>()"))
            .collect();
        format!(
            "format!(\"_{}\", {})",
            placeholders.join("_"),
            calls.join(", "),
        )
    }
}

/// Generate a Rust expression that produces a type-qualified mock ID string at runtime.
///
/// For non-generic items, returns a plain string literal: `"fns_foo".to_string()`
/// For generic items, returns a format! that appends type_name for each type param:
/// `format!("fns_foo<{}>", std::any::type_name::<T>())`
fn gen_mock_id_expr(base_id: &str, generics: &GenericParams) -> String {
    let type_params: Vec<&str> = generics
        .params
        .iter()
        .filter_map(|p| {
            if let GenericParam::Type(tp) = p {
                Some(tp.name.as_str())
            } else {
                None
            }
        })
        .collect();

    if type_params.is_empty() {
        format!("\"{base_id}\".to_string()")
    } else {
        let format_placeholders: Vec<&str> = type_params.iter().map(|_| "{}").collect();
        let type_name_calls: Vec<String> = type_params
            .iter()
            .map(|name| format!("std::any::type_name::<{name}>()"))
            .collect();
        format!(
            "format!(\"{}_{}\", {})",
            base_id,
            format_placeholders.join("_"),
            type_name_calls.join(", "),
        )
    }
}

/// Combine impl-level and method-level generics for mock ID discrimination.
/// Only the type params matter — lifetimes and const params are excluded.
fn combine_generics(
    impl_generics: &GenericParams,
    method_generics: &GenericParams,
) -> GenericParams {
    let mut params = impl_generics.params.clone();
    params.extend(method_generics.params.clone());
    GenericParams {
        params,
        where_clauses: Vec::new(),
    }
}

/// Generate mock dispatch body for a free function.
///
/// Returns a function source string with the mock dispatch body.
/// The original function is preserved as `{name}_original` by the caller.
pub fn gen_mock_fn_body(crate_name: &str, fn_name: &str, func: &FunctionData) -> String {
    let base_mock_id = format!("{}_{}", crate_name, fn_name);
    let mock_id_expr = gen_mock_id_expr(&base_mock_id, &func.generics);
    let fn_generics = func.generics.to_source();
    let where_clause = func.generics.where_clause_to_source();
    let qualifiers = func.qualifiers.to_source_prefix();

    let params_str = func
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name.as_str(), p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    let input_types_str = func
        .params
        .iter()
        .map(|p| p.ty.to_source())
        .collect::<Vec<_>>()
        .join(", ");

    let input_idents_str = func
        .params
        .iter()
        .map(|p| p.name.as_str().to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let (ret_type_str, _is_async_unwrapped) = unwrap_impl_future(&func.return_type);

    // Wrap input_idents for the run_mock call (needs trailing comma for single-element tuples)
    let input_idents_tuple = if func.params.len() == 1 {
        format!("{},", input_idents_str)
    } else {
        input_idents_str.clone()
    };

    // Type tuple also needs trailing comma for single elements
    let input_types_tuple = if func.params.len() == 1 {
        format!("{},", input_types_str)
    } else {
        input_types_str.clone()
    };

    format!(
        r#"pub {qualifiers}fn {fn_name}{fn_generics}({params_str}) -> {ret_type_str} {where_clause}{{
    let mock_id = context::MockId::new_fn(&{mock_id_expr});
    match context::run_mock::<({input_types_tuple}), {ret_type_str}>(mock_id, ({input_idents_tuple})) {{
        Ok(res) => res,
        Err(e) => match e {{
            context::MockError::Other(e) => panic!("unexpected Error: {{:?}}", e),
            context::MockError::PredicateError(e) => panic!("{{:?}}", e.0),
            context::MockError::NoMatchingId => panic!("mock_crate: no mock registered for `{fn_name}`"),
            context::MockError::AlreadyRegistered => unreachable!(),
        }}
    }}
}}"#,
        fn_name = fn_name,
        qualifiers = qualifiers,
        fn_generics = fn_generics,
        params_str = params_str,
        ret_type_str = ret_type_str,
        mock_id_expr = mock_id_expr,
        input_types_tuple = input_types_tuple,
        input_idents_tuple = input_idents_tuple,
        where_clause = if where_clause.is_empty() {
            String::new()
        } else {
            format!("{} ", where_clause)
        },
    )
}

/// Generate mock dispatch body for a method within an impl block.
pub fn gen_mock_method_body(
    crate_name: &str,
    struct_name: &str,
    method_name: &str,
    method: &MethodData,
    trackable: bool,
    is_trait_impl: bool,
    struct_type_path: &str,
    impl_generics: &GenericParams,
) -> String {
    let adt_path = format!("{}_{}", crate_name, struct_name);
    let base_mock_id = format!("{}_{}", adt_path, method_name);
    // Combine impl-level and method-level generics for type discrimination
    let combined_generics = combine_generics(impl_generics, &method.generics);
    let mock_id_expr = gen_mock_id_expr(&base_mock_id, &combined_generics);

    let params_str = method
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name.as_str(), p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    let input_types_str = method
        .params
        .iter()
        .map(|p| p.ty.to_source())
        .collect::<Vec<_>>()
        .join(", ");

    // For async functions, the return type is `impl Future<Output = T>` from desugaring.
    // Extract the inner `T` to avoid `impl Trait` in turbofish and closure positions.
    let (ret_type_str, _is_async_unwrapped) = unwrap_impl_future(&method.return_type);

    let (receiver_str, self_type_prefix, self_value_prefix) = match &method.receiver {
        Receiver::Ref | Receiver::RefLifetime(_) => (
            format!("{}, ", method.receiver.to_source()),
            format!("&{}, ", struct_type_path),
            "self, ".to_string(),
        ),
        Receiver::RefMut | Receiver::RefMutLifetime(_) => (
            format!("{}, ", method.receiver.to_source()),
            format!("&mut {}, ", struct_type_path),
            "self, ".to_string(),
        ),
        Receiver::Owned => (
            "self, ".to_string(),
            format!("{}, ", struct_type_path),
            "self, ".to_string(),
        ),
        Receiver::Arbitrary(ty) => (
            format!("{}, ", method.receiver.to_source()),
            format!("{}, ", ty.to_source()),
            "self, ".to_string(),
        ),
        Receiver::None => ("".to_string(), "".to_string(), "".to_string()),
    };

    // Full type tuple for run_mock
    let full_input_types = if self_type_prefix.is_empty() {
        input_types_str.clone()
    } else if input_types_str.is_empty() {
        self_type_prefix.trim_end_matches(", ").to_string()
    } else {
        format!("{}{}", self_type_prefix, input_types_str)
    };

    // Trailing comma for single-element type tuples (must match value tuple)
    let full_input_types = match (method.receiver.has_self(), method.params.len()) {
        (true, 0) => format!("{},", full_input_types), // just self type → (T,)
        (false, 1) => format!("{},", full_input_types), // single param → (T,)
        _ => full_input_types,
    };

    // Full value tuple for run_mock
    let input_idents_str = method
        .params
        .iter()
        .map(|p| p.name.as_str().to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let full_input_values = if self_value_prefix.is_empty() {
        input_idents_str.clone()
    } else if input_idents_str.is_empty() {
        self_value_prefix.trim_end_matches(", ").to_string()
    } else {
        format!("{}{}", self_value_prefix, input_idents_str)
    };

    // Trailing comma for single-element tuples
    let full_input_values_tuple = match (method.receiver.has_self(), method.params.len()) {
        (true, 0) => format!("{},", full_input_values),
        (false, 1) => format!("{},", full_input_values),
        _ => full_input_values.clone(),
    };

    // Mock ID: instance-specific for trackable structs with self, static otherwise
    // For generic items, the mock ID string includes type_name suffixes
    let type_suffix_expr = gen_type_suffix_expr(&combined_generics);
    let adt_path_expr = if type_suffix_expr.is_empty() {
        format!("\"{}\"", adt_path)
    } else {
        format!(
            "&format!(\"{{}}{{}}\", \"{}\", {})",
            adt_path, type_suffix_expr
        )
    };
    let method_id_expr = if type_suffix_expr.is_empty() {
        format!("\"{}\"", method_name)
    } else {
        format!(
            "&format!(\"{{}}{{}}\", \"{}\", {})",
            method_name, type_suffix_expr
        )
    };
    let mock_id_construction = if trackable && method.receiver.has_self() {
        format!(
            "context::MockId::new_adt_instance({}, {}, self.adt_mock_id())",
            adt_path_expr, method_id_expr
        )
    } else {
        format!(
            "context::MockId::new_adt_static({}, {})",
            adt_path_expr, method_id_expr
        )
    };

    let method_generics = method.generics.to_source();
    let method_where = method.generics.where_clause_to_source();
    let method_where_str = if method_where.is_empty() {
        String::new()
    } else {
        format!("{} ", method_where)
    };
    let qualifiers = method.qualifiers.to_source_prefix();
    let visibility = if is_trait_impl { "" } else { "pub " };

    format!(
        r#"{visibility}{qualifiers}fn {method_name}{method_generics}({receiver_str}{params_str}) -> {ret_type_str} {method_where_str}{{
    let mock_id = {mock_id_construction};
    match context::run_mock::<({full_input_types}), {ret_type_str}>(mock_id, ({full_input_values_tuple})) {{
        Ok(res) => res,
        Err(e) => match e {{
            context::MockError::Other(e) => panic!("unexpected Error: {{:?}}", e),
            context::MockError::PredicateError(e) => panic!("{{:?}}", e.0),
            context::MockError::NoMatchingId => panic!("mock_crate: no mock registered for `{method_name}`"),
            context::MockError::AlreadyRegistered => unreachable!(),
        }}
    }}
}}"#,
        method_name = method_name,
        visibility = visibility,
        qualifiers = qualifiers,
        method_generics = method_generics,
        receiver_str = receiver_str,
        params_str = params_str,
        ret_type_str = ret_type_str,
        mock_id_construction = mock_id_construction,
        full_input_types = full_input_types,
        full_input_values_tuple = full_input_values_tuple,
        method_where_str = method_where_str,
    )
}

/// Generate wrapper newtypes and on_call for a free function.
fn gen_fn_wrappers(mock_prefix: &str, fn_name: &str, func: &FunctionData) -> String {
    let fn_cap = capitalize(fn_name);
    let base_mock_id = format!("{}_{}", mock_prefix, fn_name);
    let mock_id_expr = gen_mock_id_expr(&base_mock_id, &func.generics);
    let fn_generics = func.generics.to_source();
    let fn_where = func.generics.where_clause_to_source();
    let fn_where_str = if fn_where.is_empty() {
        String::new()
    } else {
        format!(" {fn_where}")
    };
    let is_generic = !func.generics.is_empty();

    let input_types_str = func
        .params
        .iter()
        .map(|p| p.ty.to_source())
        .collect::<Vec<_>>()
        .join(", ");

    let (ret_type_str, _is_async_unwrapped) = unwrap_impl_future(&func.return_type);

    // Type tuple (with trailing comma for single-element)
    let type_tuple = if func.params.len() == 1 {
        format!("{},", input_types_str)
    } else {
        input_types_str.clone()
    };

    // Closure params (named, for the actual closure body)
    let closure_params = func
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| format!("_{}: {}", i, p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    // Closure type params (types only, for Fn trait bound syntax)
    let closure_type_params = func
        .params
        .iter()
        .map(|p| p.ty.to_source())
        .collect::<Vec<_>>()
        .join(", ");

    // Predicate closure params (all by reference)
    let closure_params_ref = func
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| format!("_{}: &{}", i, p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    // Predicate closure type params (types only, by reference)
    let closure_type_params_ref = func
        .params
        .iter()
        .map(|p| format!("&{}", p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    // Access from &tuple reference for predicate (pass references)
    let input_access_ref = func
        .params
        .iter()
        .enumerate()
        .map(|(i, _)| format!("&input.{}", i))
        .collect::<Vec<_>>()
        .join(", ");

    // Closure args from destructured tuple
    let closure_args = func
        .params
        .iter()
        .enumerate()
        .map(|(i, _)| format!("_{}", i))
        .collect::<Vec<_>>()
        .join(", ");

    // Destructure for return closure (value destructure)
    let destructure = if func.params.is_empty() {
        "".to_string()
    } else {
        func.params
            .iter()
            .enumerate()
            .map(|(i, _)| format!("_{}", i))
            .collect::<Vec<_>>()
            .join(", ")
    };

    // The full destructure pattern with trailing comma (for tuples)
    let destructure_pattern = if func.params.is_empty() {
        "()".to_string()
    } else {
        format!("({},)", destructure)
    };

    // Access from &tuple reference for predicate
    let input_access = func
        .params
        .iter()
        .enumerate()
        .map(|(i, _)| format!("input.{}", i))
        .collect::<Vec<_>>()
        .join(", ");

    // Predicate/Return wrapper structs — only for non-generic functions
    let wrapper_structs = if is_generic {
        String::new()
    } else {
        format!(
            r#"pub struct Predicate{fn_cap}(pub context::Predicate);
pub struct Return{fn_cap}(pub context::ReturnValDoublePointer);

impl Return{fn_cap} {{
    pub fn from_fn(closure: impl Fn({closure_type_params}) -> {ret_type_str} + 'static) -> Self {{
        Self(context::ReturnValDoublePointer::from_fn(
            Box::new(move |{destructure_pattern}| closure({closure_args}))
        ))
    }}
}}

impl Predicate{fn_cap} {{
    pub fn from_fn(closure: impl Fn({closure_type_params_ref}) -> context::errors::PredicateResult<()> + 'static) -> Self {{
        let mock_id = context::MockId::new_fn("{mock_id}");
        let cond = context::ConditionDoublePointer::from_fn(
            Box::new(move |input: &({type_tuple})| closure({input_access_ref}))
        );
        Self(context::Predicate::create_single::<({type_tuple})>(&mock_id, cond))
    }}
}}
"#,
            fn_cap = fn_cap,
            mock_id = base_mock_id,
            closure_type_params = closure_type_params,
            closure_type_params_ref = closure_type_params_ref,
            closure_args = closure_args,
            ret_type_str = ret_type_str,
            type_tuple = type_tuple,
            destructure_pattern = destructure_pattern,
            input_access_ref = input_access_ref,
        )
    };

    format!(
        r#"{wrapper_structs}
pub fn on_call_{fn_name}{fn_generics}(condition: impl Fn({closure_type_params_ref}) -> bool + 'static, ret: impl Fn({closure_type_params}) -> {ret_type_str} + 'static){fn_where_str} {{
    let mock_id = context::MockId::new_fn(&{mock_id_expr});
    let cond = context::ConditionDoublePointer::from_fn(
        Box::new(move |input: &({type_tuple})| {{
            if condition({input_access_ref}) {{
                Ok(())
            }} else {{
                Err("on_call condition failed for {fn_name}".into())
            }}
        }})
    );
    let ret_ptr = context::ReturnValDoublePointer::from_fn(
        Box::new(move |{destructure_pattern}| ret({closure_args}))
    );
    context::add_on_call::<({type_tuple})>(
        &mock_id,
        cond,
        ret_ptr,
        None,
    ).unwrap();
}}

pub fn expect_{fn_name}{fn_generics}(condition: impl Fn({closure_type_params_ref}) -> context::errors::PredicateResult<()> + 'static, ret: impl Fn({closure_type_params}) -> {ret_type_str} + 'static, modifier: context::TimesModifier, checkpoint: Option<&str>){fn_where_str} {{
    let mock_id = context::MockId::new_fn(&{mock_id_expr});
    let cond = context::ConditionDoublePointer::from_fn(
        Box::new(move |input: &({type_tuple})| condition({input_access_ref}))
    );
    let ret_ptr = context::ReturnValDoublePointer::from_fn(
        Box::new(move |{destructure_pattern}| ret({closure_args}))
    );
    context::add_expectation::<({type_tuple}), {ret_type_str}>(
        &mock_id, cond, Some(ret_ptr),
        checkpoint.map(|s| context::CheckpointName(s.to_string())),
        modifier,
    ).unwrap();
}}

pub fn sequence_{fn_name}{fn_generics}(seq_name: &str, index: usize, condition: impl Fn({closure_type_params_ref}) -> context::errors::PredicateResult<()> + 'static, ret: impl Fn({closure_type_params}) -> {ret_type_str} + 'static){fn_where_str} {{
    let mock_id = context::MockId::new_fn(&{mock_id_expr});
    let _ = context::register_mock(&mock_id);
    let cond = context::ConditionDoublePointer::from_fn(
        Box::new(move |input: &({type_tuple})| condition({input_access_ref}))
    );
    context::add_expectation_to_sequence::<({type_tuple}), {ret_type_str}>(
        &mock_id, cond, Some(Box::new(move |{destructure_pattern}| ret({closure_args}))),
        seq_name, index, None,
    ).unwrap();
}}
"#,
        wrapper_structs = wrapper_structs,
        fn_name = fn_name,
        fn_generics = fn_generics,
        fn_where_str = fn_where_str,
        mock_id_expr = mock_id_expr,
        closure_type_params = closure_type_params,
        closure_type_params_ref = closure_type_params_ref,
        closure_args = closure_args,
        ret_type_str = ret_type_str,
        type_tuple = type_tuple,
        destructure_pattern = destructure_pattern,
        input_access_ref = input_access_ref,
    )
}

/// Computed context for generating on_call_* method bodies.
/// Shared between trait default methods and inherent impl wrappers.
struct OnCallContext {
    /// Fn trait bound params for the condition closure (by reference)
    pub closure_type_params_ref_str: String,
    /// Fn trait bound params for the return closure (by value)
    pub closure_type_params_str: String,
    /// Return type string
    pub ret_type_str: String,
    /// Full type tuple for DoublePointer generics
    pub full_type_tuple: String,
    /// Input access pattern for condition (e.g., "input.0, &input.1")
    pub input_access_ref: String,
    /// Destructure pattern for return closure (e.g., "(_self, _0,)")
    pub destructure_pattern: String,
    /// Closure arg names for return closure (e.g., "_self, _0")
    pub closure_args_str: String,
}

impl OnCallContext {
    /// Build the on_call context from method data and the self type string.
    /// `self_type` is the type used in the type tuple (e.g., "&Foo", "&Self").
    fn new(method: &MethodData, self_type: &str) -> Self {
        let input_types_str = method
            .params
            .iter()
            .map(|p| p.ty.to_source())
            .collect::<Vec<_>>()
            .join(", ");

        let ret_type_str = method.return_type.to_source();

        let self_already_ref = method.receiver.is_ref() || method.receiver.is_ref_mut();
        let self_is_mut_ref = method.receiver.is_ref_mut();

        // Full type tuple: (self_type, param_types...)
        let full_type_tuple = if self_type.is_empty() && input_types_str.is_empty() {
            "".to_string()
        } else if self_type.is_empty() {
            if method.params.len() == 1 {
                format!("{},", input_types_str)
            } else {
                input_types_str.clone()
            }
        } else if input_types_str.is_empty() {
            format!("{},", self_type)
        } else {
            format!("{}, {}", self_type, input_types_str)
        };

        // Condition closure type params (by reference)
        let condition_self_type = if self_is_mut_ref {
            // &mut Foo → &Foo for condition (strip one & level for the reborrow)
            let inner = self_type.strip_prefix("&mut ").unwrap_or(self_type);
            format!("&{}", inner)
        } else {
            self_type.to_string()
        };
        let mut closure_type_params_ref = Vec::new();
        if method.receiver.has_self() {
            if self_already_ref {
                closure_type_params_ref.push(condition_self_type.clone());
            } else {
                closure_type_params_ref.push(format!("&{}", self_type));
            }
        }
        for p in method.params.iter() {
            closure_type_params_ref.push(format!("&{}", p.ty.to_source()));
        }

        // Return closure type params (by value)
        let mut closure_type_params = Vec::new();
        if method.receiver.has_self() {
            closure_type_params.push(self_type.to_string());
        }
        for p in method.params.iter() {
            closure_type_params.push(p.ty.to_source());
        }

        // Input access for condition
        let total_fields = (if method.receiver.has_self() { 1 } else { 0 }) + method.params.len();
        let input_access_ref = (0..total_fields)
            .map(|i| {
                if i == 0 && self_is_mut_ref {
                    format!("&*input.{}", i)
                } else if i == 0 && self_already_ref {
                    format!("input.{}", i)
                } else {
                    format!("&input.{}", i)
                }
            })
            .collect::<Vec<_>>()
            .join(", ");

        // Closure args and destructure
        let mut closure_args = Vec::new();
        if method.receiver.has_self() {
            closure_args.push("_self".to_string());
        }
        for (i, _) in method.params.iter().enumerate() {
            closure_args.push(format!("_{}", i));
        }

        let destructure_pattern = if total_fields == 0 {
            "()".to_string()
        } else {
            let d: Vec<String> = (0..total_fields)
                .map(|i| {
                    if i == 0 && method.receiver.has_self() {
                        "_self".to_string()
                    } else {
                        format!("_{}", i - if method.receiver.has_self() { 1 } else { 0 })
                    }
                })
                .collect();
            format!("({},)", d.join(", "))
        };

        Self {
            closure_type_params_ref_str: closure_type_params_ref.join(", "),
            closure_type_params_str: closure_type_params.join(", "),
            ret_type_str,
            full_type_tuple,
            input_access_ref,
            destructure_pattern,
            closure_args_str: closure_args.join(", "),
        }
    }

    /// Generate the on_call body (the code between { and } of the on_call method).
    /// `mock_id_expr` and `object_mock_id_expr` are the Rust expressions for the mock IDs.
    fn gen_body(&self, method_name: &str, mock_id_expr: &str, object_mock_id_expr: &str) -> String {
        format!(
            r#"        let mock_id = {mock_id_expr};
        let object_mock_id = {object_mock_id_expr};
        let cond = context::ConditionDoublePointer::from_fn(
            Box::new(move |input: &({full_type_tuple})| {{
                if condition({input_access_ref}) {{
                    Ok(())
                }} else {{
                    Err("on_call condition failed for {method_name}".to_string().into())
                }}
            }})
        );
        let ret_ptr = context::ReturnValDoublePointer::from_fn(
            Box::new(move |{destructure_pattern}| ret({closure_args_str}))
        );
        context::add_method_on_call::<({full_type_tuple})>(
            &object_mock_id,
            "{method_name}",
            &mock_id,
            cond,
            ret_ptr,
            None,
        ).unwrap();"#,
            mock_id_expr = mock_id_expr,
            object_mock_id_expr = object_mock_id_expr,
            method_name = method_name,
            full_type_tuple = self.full_type_tuple,
            input_access_ref = self.input_access_ref,
            destructure_pattern = self.destructure_pattern,
            closure_args_str = self.closure_args_str,
        )
    }
}

/// Generate wrapper newtypes and on_call for an impl method.
/// `struct_name` is the bare struct name (for mock IDs and wrapper type names).
/// `struct_type_path` is the fully qualified path for use in generated code (e.g., "a::nested::Inner").
fn gen_method_wrappers(
    path: &ModPath,
    struct_name: &str,
    method_name: &str,
    method: &MethodData,
    trackable: bool,
    struct_type_path: &str,
    ret_type_override: Option<&str>,
    impl_generics: &GenericParams,
    trait_name: Option<&str>,
    needs_on_call_disambiguation: bool,
) -> String {
    // For trait impls with the same method name (e.g., multiple `impl From<X> for Body`),
    // disambiguate the suffix using the first param type to avoid duplicate struct names.
    let suffix = if trait_name.is_some() && !method.params.is_empty() {
        let param_type = method.params[0].ty.to_source();
        let sanitized: String = param_type.chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        format!("{}{}_{}", capitalize(struct_name), capitalize(method_name), sanitized)
    } else {
        format!("{}{}", capitalize(struct_name), capitalize(method_name))
    };

    // Disambiguate the on_call_ method name for trait impls ONLY when there's an
    // actual conflict (multiple traits with the same method name on the same type).
    let on_call_name = if needs_on_call_disambiguation {
        match trait_name {
            Some(trait_n) => {
                let short_trait = trait_n.rsplit("::").next().unwrap_or(trait_n);
                if !method.params.is_empty() {
                    let param_type = method.params[0].ty.to_source();
                    let sanitized: String = param_type.chars()
                        .filter(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    format!("on_call_{}_{}_{}", short_trait.to_lowercase(), method_name, sanitized)
                } else {
                    format!("on_call_{}_{}", short_trait.to_lowercase(), method_name)
                }
            }
            None => format!("on_call_{}", method_name),
        }
    } else {
        format!("on_call_{}", method_name)
    };

    let object_mock_id = path.mock_prefix(struct_name);

    let ret_type_str = if let Some(override_ty) = ret_type_override {
        override_ty.to_string()
    } else {
        let (unwrapped, _) = unwrap_impl_future(&method.return_type);
        unwrapped
    };

    // Self type for the type tuple
    let self_type = match &method.receiver {
        Receiver::Ref | Receiver::RefLifetime(_) => format!("&{}", struct_type_path),
        Receiver::RefMut | Receiver::RefMutLifetime(_) => format!("&mut {}", struct_type_path),
        Receiver::Owned => struct_type_path.to_string(),
        Receiver::Arbitrary(ty) => ty.to_source(),
        Receiver::None => "".to_string(),
    };

    // Shared context for closure types, type tuples, etc.
    let ctx = OnCallContext::new(method, &self_type);

    // For trait impls, some impl-level generics (like T in `impl<T> TryFrom<Request<T>> for Request`)
    // don't appear in the self type and would cause E0207 if kept on the inherent impl.
    // Split: params referenced in the self type stay on impl, others move to method.
    let (impl_gen_source, method_gen_source, method_where_str) = if trait_name.is_some() && !impl_generics.is_empty() {
        let self_type_str = struct_type_path;
        let mut keep_on_impl = Vec::new();
        let mut move_to_method = Vec::new();
        let mut keep_where = Vec::new();
        let mut move_where = Vec::new();
        for param in &impl_generics.params {
            let name = match param {
                GenericParam::Type(tp) => &tp.name,
                GenericParam::Lifetime(lp) => &lp.name,
                GenericParam::Const(cp) => &cp.name,
            };
            if self_type_str.contains(name.as_str()) {
                keep_on_impl.push(param.clone());
            } else {
                move_to_method.push(param.clone());
            }
        }
        // Split where clauses: predicates mentioning moved params go to method
        for wc in &impl_generics.where_clauses {
            let wc_source = wc.to_source();
            let moved = move_to_method.iter().any(|p| {
                let name = match p {
                    GenericParam::Type(tp) => &tp.name,
                    GenericParam::Lifetime(lp) => &lp.name,
                    GenericParam::Const(cp) => &cp.name,
                };
                wc_source.contains(name.as_str())
            });
            if moved { move_where.push(wc.clone()); } else { keep_where.push(wc.clone()); }
        }
        let impl_params = GenericParams { params: keep_on_impl, where_clauses: keep_where };
        let mut method_params = GenericParams { params: move_to_method, where_clauses: move_where };
        // Also include the original method generics
        method_params.params.extend(method.generics.params.clone());
        method_params.where_clauses.extend(method.generics.where_clauses.clone());
        let method_where = method_params.where_clause_to_source();
        (
            impl_params.to_source(),
            method_params.to_source(),
            if method_where.is_empty() { String::new() } else { format!(" {method_where}") },
        )
    } else {
        let method_where = method.generics.where_clause_to_source();
        (
            impl_generics.to_source(),
            method.generics.to_source(),
            if method_where.is_empty() { String::new() } else { format!(" {method_where}") },
        )
    };
    let impl_where = if trait_name.is_some() && !impl_generics.is_empty() {
        // Recompute from the kept params
        let self_type_str = struct_type_path;
        let keep_params: Vec<&GenericParam> = impl_generics.params.iter().filter(|p| {
            let name = match p {
                GenericParam::Type(tp) => &tp.name,
                GenericParam::Lifetime(lp) => &lp.name,
                GenericParam::Const(cp) => &cp.name,
            };
            self_type_str.contains(name.as_str())
        }).collect();
        let keep_where: Vec<_> = impl_generics.where_clauses.iter().filter(|wc| {
            let wc_source = wc.to_source();
            !impl_generics.params.iter().any(|p| {
                let name = match p {
                    GenericParam::Type(tp) => &tp.name,
                    GenericParam::Lifetime(lp) => &lp.name,
                    GenericParam::Const(cp) => &cp.name,
                };
                !self_type_str.contains(name.as_str()) && wc_source.contains(name.as_str())
            })
        }).collect();
        let combined: Vec<String> = keep_where.iter().map(|wc| wc.to_source()).collect();
        if combined.is_empty() { String::new() } else { format!("where {}", combined.join(", ")) }
    } else {
        impl_generics.where_clause_to_source()
    };
    let is_generic = !impl_generics.is_empty() || !method.generics.is_empty();

    // Wrapper structs only for non-generic types
    let wrapper_structs = if is_generic {
        String::new()
    } else {
        format!(
            r#"pub struct Predicate{suffix}(pub context::Predicate);
pub struct Return{suffix}(pub context::ReturnValDoublePointer);

impl Return{suffix} {{
    pub fn from_fn(closure: impl Fn({closure_type_params_str}) -> {ret_type_str} + 'static) -> Self {{
        Self(context::ReturnValDoublePointer::from_fn(
            Box::new(move |{destructure_pattern}| closure({closure_args_str}))
        ))
    }}
}}

impl Predicate{suffix} {{
    pub fn from_fn(closure: impl Fn({closure_type_params_ref_str}) -> context::errors::PredicateResult<()> + 'static) -> Self {{
        let mock_id = context::MockId::new_adt_static("{object_mock_id}", "{method_name}");
        let cond = context::ConditionDoublePointer::from_fn(
            Box::new(move |input: &({full_type_tuple})| closure({input_access_ref}))
        );
        Self(context::Predicate::create_single::<({full_type_tuple})>(&mock_id, cond))
    }}
}}
"#,
            suffix = suffix,
            object_mock_id = object_mock_id,
            method_name = method_name,
            closure_type_params_str = ctx.closure_type_params_str,
            closure_type_params_ref_str = ctx.closure_type_params_ref_str,
            closure_args_str = ctx.closure_args_str,
            ret_type_str = ret_type_str,
            full_type_tuple = ctx.full_type_tuple,
            destructure_pattern = ctx.destructure_pattern,
            input_access_ref = ctx.input_access_ref,
        )
    };

    // Mock ID construction
    let has_receiver = method.receiver.has_self();
    let instance_scoped = trackable && has_receiver;
    let on_call_self_param = if instance_scoped { "&self, " } else { "" };

    let combined = combine_generics(impl_generics, &method.generics);
    let type_suffix = gen_type_suffix_expr(&combined);
    let adt_path_str = if type_suffix.is_empty() {
        format!("\"{}\"", object_mock_id)
    } else {
        format!(
            "&format!(\"{{}}{{}}\", \"{}\", {})",
            object_mock_id, type_suffix
        )
    };
    let method_id_str = if type_suffix.is_empty() {
        format!("\"{}\"", method_name)
    } else {
        format!(
            "&format!(\"{{}}{{}}\", \"{}\", {})",
            method_name, type_suffix
        )
    };
    let mock_id_expr = if instance_scoped {
        format!(
            "context::MockId::new_adt_instance({}, {}, self.adt_mock_id())",
            adt_path_str, method_id_str
        )
    } else {
        format!(
            "context::MockId::new_adt_static({}, {})",
            adt_path_str, method_id_str
        )
    };
    let object_mock_id_expr = if instance_scoped {
        format!("context::AdtId::new({}, self.adt_mock_id())", adt_path_str)
    } else {
        format!(
            "context::AdtId::new({}, context::AdtIdNumber::default())",
            adt_path_str
        )
    };

    let on_call_body = ctx.gen_body(method_name, &mock_id_expr, &object_mock_id_expr);
    let impl_where_str = if impl_where.is_empty() {
        String::new()
    } else {
        format!(" {}", impl_where)
    };

    // Check if the ret closure needs HRTB — when the return type contains a borrow,
    // the closure needs explicit lifetime annotation tying return refs to input refs.
    let ret_needs_hrtb = method.return_type.contains_reference();
    let (ret_fn_prefix, ret_closure_params, ret_closure_ret) = if ret_needs_hrtb {
        let lt_name = "__on_call";
        // Build modified param types with the HRTB lifetime
        let mut modified_params = Vec::new();
        if method.receiver.has_self() {
            let self_repr = match &method.receiver {
                Receiver::Ref | Receiver::RefLifetime(_) => format!("&'{} {}", lt_name, struct_type_path),
                Receiver::RefMut | Receiver::RefMutLifetime(_) => format!("&'{} mut {}", lt_name, struct_type_path),
                _ => self_type.to_string(),
            };
            modified_params.push(self_repr);
        }
        for p in method.params.iter() {
            modified_params.push(p.ty.with_lifetime_replacing_anonymous(lt_name).to_source());
        }
        let modified_ret = method.return_type.with_lifetime_replacing_anonymous(lt_name).to_source();
        // Only add HRTB if the lifetime actually appears in at least one input param.
        // If it only appears in the return type (e.g., Pin<&mut Self> -> Pin<&mut Inner>
        // where the inner ref can't be tied to an input), the HRTB is invalid (E0582).
        let lt_in_inputs = modified_params.iter().any(|p| p.contains(lt_name));
        if lt_in_inputs {
            (format!("for<'{}> ", lt_name), modified_params.join(", "), modified_ret)
        } else {
            // Fall back to no HRTB — let the compiler use regular elision
            (String::new(), ctx.closure_type_params_str.clone(), ret_type_str.clone())
        }
    } else {
        (String::new(), ctx.closure_type_params_str.clone(), ret_type_str.clone())
    };

    format!(
        r#"{wrapper_structs}
impl{impl_gen_source} {struct_type_path}{impl_where_str} {{
    pub fn {on_call_name}{method_gen_source}({on_call_self_param}condition: impl Fn({closure_type_params_ref_str}) -> bool + 'static, ret: impl {ret_fn_prefix}Fn({ret_closure_params}) -> {ret_closure_ret} + 'static){method_where_str} {{
{on_call_body}
    }}
}}
"#,
        wrapper_structs = wrapper_structs,
        impl_gen_source = impl_gen_source,
        struct_type_path = struct_type_path,
        impl_where_str = impl_where_str,
        on_call_name = on_call_name,
        method_gen_source = method_gen_source,
        method_where_str = method_where_str,
        closure_type_params_ref_str = ctx.closure_type_params_ref_str,
        on_call_self_param = on_call_self_param,
        on_call_body = on_call_body,
    )
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

/// Build the Public* struct name for a struct. Since the Public* struct now lives
/// in the same module as its definition, no module-path encoding is needed.
fn public_struct_name(struct_name: &str) -> String {
    format!("Public{}", capitalize(struct_name))
}

/// Generate a constructor body that:
/// 1. Constructs the struct (pub fields matched from params, private fields as PhantomData)
/// 2. Calls add_mock for every mockable method
/// 3. Returns the instance
pub fn gen_constructor_body(
    path: &ModPath,
    struct_name: &str,
    ctor_name: &str,
    constructor: &MethodData,
    all_method_ids: &[ItemId],
    items: &ItemStore,
    all_public: bool,
    struct_data: &StructData,
    is_trait_impl: bool,
) -> String {
    let params_str = constructor
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name.as_str(), p.ty.to_source()))
        .collect::<Vec<_>>()
        .join(", ");

    let ret_type_str = constructor.return_type.to_source();

    // Build field initializers for the build-phase fallback (direct construction)
    let field_inits: Vec<String> = struct_data
        .fields
        .iter()
        .map(|&fid| {
            let fi = items.get(fid);
            let fd = match &fi.kind {
                ItemKind::Field(fd) => fd,
                _ => return String::new(),
            };
            let field_name = &fi.name;
            if fi.is_pub() {
                let field_ty = fd.ty.to_source();
                let has_matching_param = constructor
                    .params
                    .iter()
                    .any(|p| p.name == *field_name && p.ty.to_source() == field_ty);
                if has_matching_param {
                    format!("            {}", field_name)
                } else {
                    format!("            {}: Default::default()", field_name)
                }
            } else {
                format!("            {}: std::marker::PhantomData", field_name)
            }
        })
        .collect();

    // Add _adt_mock_id only for OwnField trackable structs (not Delegated)
    let has_own_mock_id = struct_data
        .trackability
        .resolved()
        .is_some_and(|t| matches!(t, Trackability::OwnField));
    let adt_mock_id_init = if has_own_mock_id {
        "            _adt_mock_id: context::new_id(),\n"
    } else {
        ""
    };

    let field_inits_str = field_inits.join(",\n");

    // Generate register_method calls for every mockable method (methods with a self receiver)
    let object_mock_id_prefix = path.mock_prefix(struct_name);
    let mock_registrations: Vec<String> = all_method_ids.iter()
        .filter_map(|&mid| {
            let mi = items.get(mid);
            let md = match &mi.kind { ItemKind::Method(md) => md, _ => return None };
            if md.receiver.is_none() { return None; }
            let method_name = &mi.name;

            if all_public {
                Some(format!(
                    r#"        let _ = context::register_mock(&context::MockId::new_adt_static("{object_mock_id_prefix}", "{method_name}"));"#,
                    object_mock_id_prefix = object_mock_id_prefix,
                    method_name = method_name,
                ))
            } else {
                Some(format!(
                    r#"        let _ = context::register_mock(&context::MockId::new_adt_instance("{object_mock_id_prefix}", "{method_name}", slf.adt_mock_id()));"#,
                    object_mock_id_prefix = object_mock_id_prefix,
                    method_name = method_name,
                ))
            }
        })
        .collect();

    let mock_registrations_str = mock_registrations.join("\n");

    let struct_generic_args = struct_data.generics.to_args();
    let public_struct_name = format!("{}{}", public_struct_name(struct_name), struct_generic_args);

    // Input type tuple for the constructor (params only, no self)
    let ctor_input_types = constructor
        .params
        .iter()
        .map(|p| p.ty.to_source())
        .collect::<Vec<_>>()
        .join(", ");
    let ctor_input_types_tuple = if constructor.params.len() == 1 {
        format!("{},", ctor_input_types)
    } else {
        ctor_input_types.clone()
    };

    // Input values for run_mock
    let ctor_input_values = constructor
        .params
        .iter()
        .map(|p| p.name.as_str().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let ctor_input_values_tuple = if constructor.params.len() == 1 {
        format!("{},", ctor_input_values)
    } else {
        ctor_input_values.clone()
    };

    // Mock ID expression: instance-specific for trackable, static for all-public
    let ctor_adt_path = path.mock_prefix(struct_name);
    let ctor_mock_id_check = if all_public {
        format!(
            "context::MockId::new_adt_static(\"{}\", \"{}\")",
            ctor_adt_path, ctor_name
        )
    } else {
        // For trackable structs, on_call_new is instance-specific — but at constructor dispatch
        // time we don't have an instance yet. Use the static mock_id for the constructor.
        format!(
            "context::MockId::new_adt_static(\"{}\", \"{}\")",
            ctor_adt_path, ctor_name
        )
    };

    // Determine whether the fallback branches can construct the struct directly.
    // If the struct derives Default we can fill unmatched public fields with Default::default().
    // Determine whether the fallback can construct the struct directly
    let all_fields_satisfied = struct_data.fields.iter().all(|&fid| {
        let fi = items.get(fid);
        if !fi.is_pub() {
            return true;
        } // private fields → PhantomData, always satisfied
        let field_ty = match &fi.kind {
            ItemKind::Field(fd) => fd.ty.to_source(),
            _ => return false,
        };
        constructor
            .params
            .iter()
            .any(|p| p.name == fi.name && p.ty.to_source() == field_ty)
    });
    let can_fallback = struct_data.has_default() || all_fields_satisfied;

    let full_name = if path.segments.is_empty() {
        format!("{}::{}", path.crate_name, struct_name)
    } else {
        format!("{}::{}::{}", path.crate_name, path.mod_path(), struct_name)
    };

    let direct_construction = if struct_data.kind == StructKind::Tuple {
        // Tuple struct: Self(field0, field1, ..., context::new_id())
        let mut tuple_args: Vec<String> = struct_data.fields.iter().map(|&fid| {
            let fi = items.get(fid);
            if fi.is_pub() {
                let fd = match &fi.kind { ItemKind::Field(fd) => fd, _ => return "Default::default()".to_string() };
                let field_ty = fd.ty.to_source();
                let has_matching_param = constructor.params.iter()
                    .any(|p| p.ty.to_source() == field_ty);
                if has_matching_param {
                    // Find param by type match (tuple fields matched by position/type)
                    constructor.params.iter()
                        .find(|p| p.ty.to_source() == field_ty)
                        .map(|p| p.name.as_str().to_string())
                        .unwrap_or_else(|| "Default::default()".to_string())
                } else {
                    "Default::default()".to_string()
                }
            } else {
                "std::marker::PhantomData".to_string()
            }
        }).collect();
        if has_own_mock_id {
            tuple_args.push("context::new_id()".to_string());
        }
        format!("Self({})", tuple_args.join(", "))
    } else {
        format!(
            r#"Self {{
{field_inits_str},
{adt_mock_id_init}            }}"#,
            field_inits_str = field_inits_str,
            adt_mock_id_init = adt_mock_id_init,
        )
    };

    let no_mock_panic = format!(
        r#"panic!("mock_crate: no mock registered for constructor `{ctor_name}` of `{full_name}` — \
struct does not derive Default, so a mock_struct! invocation with on_call for this constructor is required")"#,
        ctor_name = ctor_name,
        full_name = full_name,
    );

    let fallback_expr = if can_fallback {
        &direct_construction
    } else {
        &no_mock_panic
    };

    let visibility = if is_trait_impl { "" } else { "pub " };
    let method_generics = constructor.generics.to_source();
    let method_where = constructor.generics.where_clause_to_source();
    let method_where_str = if method_where.is_empty() {
        String::new()
    } else {
        format!(" {method_where}")
    };

    format!(
        r#"{visibility}fn {ctor_name}{method_generics}({params_str}) -> {ret_type_str}{method_where_str} {{
        let mock_id = {ctor_mock_id_check};
        let slf: Self = if context::contains_id(&mock_id) {{
            let public: {public_struct_name} = context::run_mock::<({ctor_input_types_tuple}), {public_struct_name}>(mock_id, ({ctor_input_values_tuple})).unwrap();
            public.into()
        }} else {{
            {fallback_expr}
        }};
{mock_registrations_str}
        slf
    }}"#,
        visibility = visibility,
        ctor_name = ctor_name,
        method_generics = method_generics,
        params_str = params_str,
        ret_type_str = ret_type_str,
        method_where_str = method_where_str,
        ctor_mock_id_check = ctor_mock_id_check,
        public_struct_name = public_struct_name,
        ctor_input_types_tuple = ctor_input_types_tuple,
        ctor_input_values_tuple = ctor_input_values_tuple,
        mock_registrations_str = mock_registrations_str,
        fallback_expr = fallback_expr,
    )
}

/// Check if a method is a constructor (no self receiver, returns Self or the struct type)
pub fn is_constructor(method_name: &str, method: &MethodData, struct_name: &str) -> bool {
    if method.receiver.has_self() {
        return false;
    }
    if method.return_type.is_unit() {
        return false;
    }
    let ty_str = method.return_type.to_source();
    ty_str == "Self" || ty_str == struct_name
        || ty_str.starts_with(&format!("{}<", struct_name))
        || ty_str == format!("crate::{}", struct_name)
        || ty_str.ends_with(&format!("::{}", struct_name))
        || ty_str.starts_with(&format!("crate::{}<", struct_name))
}

/// Generate a `Public{...}` struct containing only the public fields of the original,
/// plus an `Into<{StructName}>` impl that fills in private fields (PhantomData) and adt_mock_id.
///
/// `public_name` is the name for the generated struct (e.g., "PublicMockStruct" or "PublicANestedInner").
/// `struct_path` is the module-qualified struct name WITHOUT generic params (e.g., "generics::Wrapper").
/// Generic params are taken from `struct_data.generics` and appended where needed in type positions.
/// In struct literal expressions, only the bare path is used (Rust infers the generics).
pub fn gen_public_struct(
    public_name: &str,
    struct_path: &str,
    struct_data: &StructData,
    items: &ItemStore,
) -> String {
    let generics = struct_data.generics.to_source();
    let generic_args = struct_data.generics.to_args();
    let where_clause = struct_data.generics.where_clause_to_source();
    let where_str = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" {where_clause}")
    };
    // Type-position form: generics::Wrapper<T>  (args only, no bounds)
    let struct_type = format!("{struct_path}{generic_args}");

    let pub_fields: Vec<String> = struct_data
        .fields
        .iter()
        .filter_map(|&fid| {
            let fi = items.get(fid);
            if !fi.is_pub() {
                return None;
            }
            let fd = match &fi.kind {
                ItemKind::Field(fd) => fd,
                _ => return None,
            };
            Some(format!("    pub {}: {},", fi.name, fd.ty.to_source()))
        })
        .collect();
    let pub_fields_str = pub_fields.join("\n");

    let field_mappings: Vec<String> = struct_data
        .fields
        .iter()
        .map(|&fid| {
            let fi = items.get(fid);
            if fi.is_pub() {
                format!("            {}: self.{},", fi.name, fi.name)
            } else {
                format!("            {}: std::marker::PhantomData,", fi.name)
            }
        })
        .collect();

    let adt_mock_id_field = if matches!(
        struct_data.trackability.resolved(),
        Some(Trackability::OwnField)
    ) {
        "            _adt_mock_id: context::new_id(),\n"
    } else {
        ""
    };

    let field_mappings_str = field_mappings.join("\n");

    // Build the struct construction expression — different for tuple vs named structs
    let construction_expr = if struct_data.kind == StructKind::Tuple {
        let mut args: Vec<String> = struct_data.fields.iter().map(|&fid| {
            let fi = items.get(fid);
            if fi.is_pub() {
                format!("self.{}", fi.name)
            } else {
                "std::marker::PhantomData".to_string()
            }
        }).collect();
        if matches!(struct_data.trackability.resolved(), Some(Trackability::OwnField)) {
            args.push("context::new_id()".to_string());
        }
        format!("        {}({})", struct_path, args.join(", "))
    } else {
        format!(
            "        {} {{\n{}\n{}        }}",
            struct_path, field_mappings_str, adt_mock_id_field
        )
    };

    format!(
        r#"pub struct {public_name}{generics}{where_str} {{
{pub_fields_str}
}}

impl{generics} Into<{struct_type}> for {public_name}{generic_args}{where_str} {{
    fn into(self) -> {struct_type} {{
{construction_expr}
    }}
}}
"#,
        public_name = public_name,
        generics = generics,
        generic_args = generic_args,
        where_str = where_str,
        struct_type = struct_type,
        pub_fields_str = pub_fields_str,
        construction_expr = construction_expr,
    )
}

/// Generate the entire crate body from the analysis model.
///
/// Generates all mockable items (definitions + mock dispatch + convenience API)
/// in a single pass. Convenience wrappers for all items (including submodule items)
/// are placed at the crate root level.
pub fn gen_crate_from_model(api: &CrateApiModel) -> String {
    let root_path = ModPath::root(&api.crate_name);
    gen_module_items(api.root, &api.items, &root_path, &api.crate_name)
}

/// Generate all items for a module (recursive).
/// Wrappers (on_call, expect, Predicate*, Return*, Public*) are emitted inside
/// the same module as their definitions, so stripped paths resolve correctly.
fn gen_module_items(
    module_id: ItemId,
    items: &ItemStore,
    path: &ModPath,
    crate_name: &str,
) -> String {
    let module_item = items.get(module_id);
    let is_public_module = module_item.is_pub() || module_id.0 == 0; // root is always public
    let ItemKind::Module(ref module_data) = module_item.kind else {
        return String::new();
    };
    let children = module_data.children.clone();
    let use_statements = module_data.use_statements.clone();

    let mut source = String::new();
    let mut emitted_public_structs = std::collections::HashSet::new();

    // Emit use statements first — these provide the import paths that types depend on
    for use_stmt in &use_statements {
        source.push_str(use_stmt);
        source.push_str("\n");
    }
    if !use_statements.is_empty() {
        source.push_str("\n");
    }

    // Pre-compute which trait-impl method names conflict (same method name on same self-type
    // from different trait impls). Only conflicting names need disambiguation in on_call_*.
    let conflicting_on_call: std::collections::HashSet<(String, String)> = {
        // Map: (self_type_name, method_name) → count of distinct trait impls
        let mut counts: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
        for &cid in &children {
            let child = items.get(cid);
            if let ItemKind::Impl(ref imp) = child.kind {
                if imp.is_derived || imp.trait_name.is_none() { continue; }
                for &mid in &imp.methods {
                    let mi = items.get(mid);
                    if let ItemKind::Method(ref _md) = mi.kind {
                        let key = (imp.self_type_name.clone(), mi.name.clone());
                        *counts.entry(key).or_insert(0) += 1;
                    }
                }
            }
        }
        counts.into_iter().filter(|(_, count)| *count > 1).map(|(key, _)| key).collect()
    };

    for &child_id in &children {
        let child = items.get(child_id);
        match &child.kind {
            // 1. Struct definitions
            ItemKind::Struct(s) => {
                source.push_str(&gen_struct_def(&child.name, s, items));
                source.push_str("\n\n");
                // Generate adt_mock_id accessor for all trackable structs.
                // Private types that are collected into the model still need
                // accessors because their methods use self.adt_mock_id().
                if s.is_trackable() {
                    source.push_str(&gen_adt_mock_id_method_struct(&child.name, s));
                    source.push_str("\n\n");
                }
            }
            // 2. Enum definitions
            ItemKind::Enum(e) => {
                source.push_str(&gen_enum_def(&child.name, e, items));
                source.push_str("\n\n");
                // Generate adt_mock_id accessor for all trackable enums
                if e.trackability.resolved().is_some_and(|t| t.is_trackable()) {
                    source.push_str(&gen_adt_mock_id_method_enum(
                        &child.name,
                        e,
                        items,
                        &children,
                    ));
                    source.push_str("\n\n");
                }
            }
            // 3. Trait definitions
            ItemKind::Trait(t) => {
                source.push_str(&gen_trait_def(&child.name, t, items, child.is_pub(), path));
                source.push_str("\n\n");
            }
            // 4. Type aliases
            ItemKind::TypeAlias(ta) => {
                let vis = if child.is_pub() { "pub " } else { "pub(crate) " };
                let generics = ta.generics.to_source();
                let where_clause = ta.generics.where_clause_to_source();
                let where_str = if where_clause.is_empty() { String::new() } else { format!(" where {}", where_clause) };
                source.push_str(&format!("{}type {}{}{} = {};", vis, child.name, generics, where_str, ta.target.to_source()));
                source.push_str("\n\n");
            }
            // 4. Free functions with mock dispatch + wrappers
            ItemKind::Function(func) => {
                source.push_str(&gen_mock_fn_body(&path.mock_prefix(""), &child.name, func));
                source.push_str("\n\n");
                source.push_str(&gen_fn_wrappers(&path.mock_prefix(""), &child.name, func));
                source.push_str("\n\n");
            }
            // 5. Impl blocks with mock dispatch + wrappers
            ItemKind::Impl(imp) => {
                // Skip derived trait impls — they're not regenerated as impl blocks
                if imp.is_derived {
                    continue;
                }

                let struct_name = &imp.self_type_name;
                // Use the resolved type ItemId for constant-time lookup
                let type_item = imp.self_type_id;
                let struct_data = type_item.and_then(|sid| {
                    if let ItemKind::Struct(ref s) = items.get(sid).kind {
                        Some(s)
                    } else {
                        None
                    }
                });
                let is_enum =
                    type_item.is_some_and(|sid| matches!(items.get(sid).kind, ItemKind::Enum(_)));
                let trackable = match type_item.map(|sid| &items.get(sid).kind) {
                    Some(ItemKind::Struct(s)) => s.is_trackable(),
                    Some(ItemKind::Enum(e)) => {
                        e.trackability.resolved().is_some_and(|t| t.is_trackable())
                    }
                    _ => false,
                };

                // For in-module code, the self type is already correctly scoped (stripped)
                let struct_type_path = imp.self_type.to_source();

                // Check if the target type is private — if so, emit impl block but
                // skip all mock wrapper generation (on_call, expect, Predicate*, Return*, Public*)
                let target_is_private = type_item.is_some_and(|sid| !items.get(sid).is_pub());

                source.push_str(&gen_impl_block(imp, items, struct_data, path, trackable, target_is_private));
                source.push_str("\n\n");

                // Skip wrapper generation for private trait impls or private target types
                if imp.is_private_trait || target_is_private {
                    continue;
                }

                // Skip wrapper generation for reference types (&T) and external types
                // — can't define inherent impls on these (E0390, E0116)
                let self_type_is_external = {
                    let s = imp.self_type.to_source();
                    // External types contain :: but don't start with crate:: or Self
                    s.contains("::") && !s.starts_with("crate::") && !s.starts_with("Self")
                        && !s.starts_with("&")
                };
                if type_item.is_none() || struct_type_path.starts_with('&') || self_type_is_external {
                    continue;
                }

                // Constructor/PublicFoo logic only applies to structs, not enums
                if !is_enum {
                    let has_constructors = imp.methods.iter().any(|&mid| {
                        let m = items.get(mid);
                        if let ItemKind::Method(ref md) = m.kind {
                            is_constructor(&m.name, md, struct_name)
                        } else {
                            false
                        }
                    });
                    if has_constructors {
                        if let Some(sd) = struct_data {
                            let pub_name = public_struct_name(struct_name);
                            if emitted_public_structs.insert(pub_name.clone()) {
                                source.push_str(&gen_public_struct(&pub_name, struct_name, sd, items));
                                source.push_str("\n\n");
                            }
                        }
                    }
                }

                for &method_id in &imp.methods {
                    let method_item = items.get(method_id);
                    let ItemKind::Method(ref method_data) = method_item.kind else {
                        continue;
                    };

                    let ret_override = if !is_enum
                        && is_constructor(&method_item.name, method_data, struct_name)
                    {
                        // Use the struct's own generics for PublicStruct, not the impl-level
                        // generics (which may include extra params from trait impls like
                        // `impl<T> TryFrom<Request<T>> for Response`).
                        let gen_args = struct_data.map(|sd| sd.generics.to_args()).unwrap_or_default();
                        Some(format!("{}{}", public_struct_name(struct_name), gen_args))
                    } else {
                        None
                    };
                    let needs_disambig = conflicting_on_call.contains(&(imp.self_type_name.clone(), method_item.name.clone()));
                    source.push_str(&gen_method_wrappers(
                        path,
                        struct_name,
                        &method_item.name,
                        method_data,
                        trackable,
                        &struct_type_path,
                        ret_override.as_deref(),
                        &imp.generics,
                        imp.trait_name.as_deref(),
                        needs_disambig,
                    ));
                    source.push_str("\n\n");
                }
            }
            // 6. Child modules (recursive)
            ItemKind::Module(_) => {
                let child_path = path.child(&child.name);
                let child_items = gen_module_items(child_id, items, &child_path, crate_name);
                let vis = if child.is_pub() { "pub " } else { "pub(crate) " };
                source.push_str(&format!("{}mod {} {{\n{}}}\n\n", vis, child.name, child_items));
            }
            _ => {}
        }
    }

    source
}

/// Generate a struct definition.
///
/// Handles three kinds:
/// - **Named structs**: `pub struct Foo { fields... }`
///   - Private fields → `PhantomData<OriginalType>`
///   - Trackable structs get `_adt_mock_id: context::AdtMockId`
/// - **Tuple structs**: `pub struct Foo(pub Type1, Type2);`
///   - Fields have numeric names ("0", "1", ...)
/// - **Unit structs**: `pub struct Foo;`
fn gen_struct_def(name: &str, s: &StructData, items: &ItemStore) -> String {
    let generics = s.generics.to_source();
    let where_clause = s.generics.where_clause_to_source();

    // Emit #[derive(...)] for traits the original struct derived
    let derive_attr = if s.derived_traits.is_empty() {
        String::new()
    } else {
        format!("#[derive({})]\n", s.derived_traits.join(", "))
    };

    if s.kind == StructKind::Unit || s.fields.is_empty() {
        return format!(
            "{}pub struct {}{}{};",
            derive_attr,
            name,
            generics,
            if where_clause.is_empty() {
                String::new()
            } else {
                format!(" {}", where_clause)
            }
        );
    }

    if s.kind == StructKind::Tuple {
        let mut field_types: Vec<String> = s
            .fields
            .iter()
            .map(|&fid| {
                let fi = items.get(fid);
                let ty = match &fi.kind {
                    ItemKind::Field(fd) => fd.ty.to_source(),
                    _ => "()".to_string(),
                };
                if fi.is_pub() {
                    format!("pub {ty}")
                } else {
                    format!("std::marker::PhantomData<{ty}>")
                }
            })
            .collect();
        if matches!(s.trackability.resolved(), Some(Trackability::OwnField)) {
            field_types.push("pub context::AdtMockId".to_string());
        }
        return if where_clause.is_empty() {
            format!(
                "{}pub struct {}{}({});",
                derive_attr,
                name,
                generics,
                field_types.join(", ")
            )
        } else {
            format!(
                "{}pub struct {}{}({}) {};",
                derive_attr,
                name,
                generics,
                field_types.join(", "),
                where_clause
            )
        };
    }

    // Plain (named) struct
    let mut fields = Vec::new();
    for &fid in &s.fields {
        let fi = items.get(fid);
        let fd = match &fi.kind {
            ItemKind::Field(fd) => fd,
            _ => continue,
        };
        if fi.is_pub() {
            fields.push(format!("    pub {}: {},", fi.name, fd.ty.to_source()));
        } else {
            fields.push(format!(
                "    {}: std::marker::PhantomData<{}>,",
                fi.name,
                fd.ty.to_source()
            ));
        }
    }
    if matches!(s.trackability.resolved(), Some(Trackability::OwnField)) {
        fields.push("    _adt_mock_id: context::AdtMockId,".to_string());
    }
    let fields_str = fields.join("\n");
    if where_clause.is_empty() {
        format!("{}pub struct {}{} {{\n{}\n}}", derive_attr, name, generics, fields_str)
    } else {
        format!(
            "{}pub struct {}{} {} {{\n{}\n}}",
            derive_attr, name, generics, where_clause, fields_str
        )
    }
}

/// Generate an enum definition (passed through from model).
fn gen_enum_def(name: &str, e: &EnumData, items: &ItemStore) -> String {
    let generics = e.generics.to_source();
    let where_clause = e.generics.where_clause_to_source();
    let variants: Vec<String> = e
        .variants
        .iter()
        .map(|&vid| {
            let vi = items.get(vid);
            let vd = match &vi.kind {
                ItemKind::Variant(vd) => vd,
                _ => return format!("    {},", vi.name),
            };
            match vd.kind {
                StructKind::Unit => format!("    {},", vi.name),
                StructKind::Tuple => {
                    let field_types: Vec<String> = vd
                        .fields
                        .iter()
                        .map(|&fid| match &items.get(fid).kind {
                            ItemKind::Field(fd) => fd.ty.to_source(),
                            _ => "()".to_string(),
                        })
                        .collect();
                    format!("    {}({}),", vi.name, field_types.join(", "))
                }
                StructKind::Plain => {
                    let field_defs: Vec<String> = vd
                        .fields
                        .iter()
                        .map(|&fid| {
                            let fi = items.get(fid);
                            let ty = match &fi.kind {
                                ItemKind::Field(fd) => fd.ty.to_source(),
                                _ => "()".to_string(),
                            };
                            format!("{}: {}", fi.name, ty)
                        })
                        .collect();
                    format!("    {} {{ {} }},", vi.name, field_defs.join(", "))
                }
            }
        })
        .collect();
    if where_clause.is_empty() {
        format!(
            "pub enum {}{} {{\n{}\n}}",
            name,
            generics,
            variants.join("\n")
        )
    } else {
        format!(
            "pub enum {}{} {} {{\n{}\n}}",
            name,
            generics,
            where_clause,
            variants.join("\n")
        )
    }
}

/// Generate an `adt_mock_id()` accessor method for a trackable struct.
/// For `OwnField`: returns the private `_adt_mock_id` field.
/// For `Delegated(field_name)`: delegates to the contained trackable field.
fn gen_adt_mock_id_method_struct(name: &str, s: &StructData) -> String {
    let generics = s.generics.to_source();
    let generic_args = s.generics.to_args();
    let where_clause = s.generics.where_clause_to_source();
    let where_str = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" {where_clause}")
    };
    let body = match s.trackability.resolved() {
        Some(Trackability::OwnField) => {
            if s.kind == StructKind::Tuple {
                // Tuple structs: _adt_mock_id is appended as the last positional field
                format!("self.{}", s.fields.len())
            } else {
                "self._adt_mock_id".to_string()
            }
        }
        Some(Trackability::Delegated(field_name)) => format!("self.{field_name}.adt_mock_id()"),
        _ => unreachable!("gen_adt_mock_id_method_struct called on non-trackable struct"),
    };
    format!(
        "impl{generics} {name}{generic_args}{where_str} {{\n    \
            pub fn adt_mock_id(&self) -> context::AdtMockId {{ {body} }}\n\
        }}"
    )
}

/// Generate an `adt_mock_id()` accessor method for a trackable enum.
/// Match on each variant and return `adt_mock_id()` from the first trackable field.
/// `siblings` are the other items in the same module, used to identify trackable types.
fn gen_adt_mock_id_method_enum(
    name: &str,
    e: &EnumData,
    items: &ItemStore,
    siblings: &[ItemId],
) -> String {
    use crate::analysis_pass::extract_base_type_name;

    let generics = e.generics.to_source();
    let generic_args = e.generics.to_args();
    let where_clause = e.generics.where_clause_to_source();
    let where_str = if where_clause.is_empty() {
        String::new()
    } else {
        format!(" {where_clause}")
    };

    // Build set of trackable type names from siblings
    let trackable_names: std::collections::HashSet<String> = siblings
        .iter()
        .filter_map(|&sid| {
            let si = items.get(sid);
            match &si.kind {
                ItemKind::Struct(s) if s.is_trackable() => Some(si.name.clone()),
                ItemKind::Enum(e)
                    if e.trackability.resolved().is_some_and(|t| t.is_trackable()) =>
                {
                    Some(si.name.clone())
                }
                _ => None,
            }
        })
        .collect();

    let arms: Vec<String> = e.variants.iter().map(|&vid| {
        let vi = items.get(vid);
        let vd = match &vi.kind { ItemKind::Variant(vd) => vd, _ => unreachable!() };

        // Find the index of the first trackable field in this variant
        // Find the index of the first trackable LOCAL field in this variant.
        // Skip fields whose type is from an external crate (full path contains ::
        // but doesn't start with crate::) to avoid false matches from name collisions.
        let trackable_idx = vd.fields.iter().position(|&fid| {
            let field = items.get(fid);
            if let ItemKind::Field(ref fd) = field.kind {
                let base = extract_base_type_name(&fd.ty);
                if !trackable_names.contains(&base) { return false; }
                let full = fd.ty.to_source();
                // Strip generic args for comparison: "Tracked<i32>" → "Tracked"
                let full_base = match full.find('<') {
                    Some(idx) => &full[..idx],
                    None => &full,
                };
                // External type: qualified path that differs from bare name
                let is_external = full_base != base && full_base.contains("::");
                !is_external
            } else { false }
        });

        // If no local trackable field found, generate a panic arm
        let Some(trackable_idx) = trackable_idx else {
            return format!("            {}::{}(..) => panic!(\"adt_mock_id: variant contains only external types\"),", name, vi.name);
        };

        match vd.kind {
            StructKind::Tuple => {
                // Tuple variant: bind by position index
                let patterns: Vec<String> = (0..vd.fields.len()).map(|i| {
                    if i == trackable_idx { "_trackable".to_string() } else { "_".to_string() }
                }).collect();
                format!("            {name}::{}({}) => _trackable.adt_mock_id(),", vi.name, patterns.join(", "))
            }
            StructKind::Plain => {
                // Struct variant: bind by field name
                let field_name = &items.get(vd.fields[trackable_idx]).name;
                format!("            {name}::{} {{ {field_name}, .. }} => {field_name}.adt_mock_id(),", vi.name)
            }
            StructKind::Unit => unreachable!("unit variants excluded from trackable enums"),
        }
    }).collect();

    format!(
        "impl{generics} {name}{generic_args}{where_str} {{\n    \
            pub fn adt_mock_id(&self) -> context::AdtMockId {{\n        \
                match self {{\n{}\n        \
                }}\n    \
            }}\n\
        }}",
        arms.join("\n")
    )
}

/// Generate a single on_call_* default method for a trait.
/// Uses `type_name::<Self>()` for mock IDs so it works for any implementor.
fn gen_trait_on_call_method(method_name: &str, method: &MethodData, _path: &ModPath) -> String {
    // Self type for the type tuple — uses `Self` (abstract)
    let self_type = match &method.receiver {
        Receiver::Ref | Receiver::RefLifetime(_) => "&Self".to_string(),
        Receiver::RefMut | Receiver::RefMutLifetime(_) => "&mut Self".to_string(),
        Receiver::Owned => "Self".to_string(),
        _ => return String::new(),
    };

    let ctx = OnCallContext::new(method, &self_type);

    // Mock ID: convert type_name::<Self>() from "fns::Foo" to "fns_Foo" to match concrete impl IDs
    let mock_id_expr = format!(
        "context::MockId::new_adt_static(&std::any::type_name::<Self>().replace(\"::\", \"_\"), \"{}\")",
        method_name
    );
    let object_mock_id_expr = format!(
        "context::AdtId::new(&std::any::type_name::<Self>().replace(\"::\", \"_\"), context::AdtIdNumber::default())"
    );

    let body = ctx.gen_body(method_name, &mock_id_expr, &object_mock_id_expr);

    format!(
        "    fn on_call_{method_name}(&self, condition: impl Fn({cond_params}) -> bool + 'static, ret: impl Fn({ret_params}) -> {ret_type} + 'static) {{\n{body}\n    }}\n",
        method_name = method_name,
        cond_params = ctx.closure_type_params_ref_str,
        ret_params = ctx.closure_type_params_str,
        ret_type = ctx.ret_type_str,
        body = body,
    )
}

/// Generate a trait definition with method signatures (no default bodies).
fn gen_trait_def(
    name: &str,
    t: &TraitData,
    items: &ItemStore,
    is_public: bool,
    path: &ModPath,
) -> String {
    let generics = t.generics.to_source();
    let where_clause = t.generics.where_clause_to_source();
    let supertraits = if t.supertraits.is_empty() {
        String::new()
    } else {
        let supers: Vec<String> = t.supertraits.iter().map(|s| s.to_source()).collect();
        format!(": {}", supers.join(" + "))
    };

    // Associated types must be emitted for both public and private traits —
    // private traits may have associated types referenced via projections
    // (e.g., <T as Trait>::AssocType) in public API signatures.
    let assoc_types: Vec<String> = t
        .associated_types
        .iter()
        .map(|&aid| {
            let ai = items.get(aid);
            let ad = match &ai.kind {
                ItemKind::AssociatedType(ad) => ad,
                _ => return String::new(),
            };
            let at_generics = ad.generics.to_source();
            let at_where = ad.generics.where_clause_to_source();
            let at_where_str = if at_where.is_empty() {
                String::new()
            } else {
                format!(" {at_where}")
            };
            let bounds = if ad.bounds.is_empty() {
                String::new()
            } else {
                let b: Vec<String> = ad.bounds.iter().map(|b| b.to_source()).collect();
                format!(": {}", b.join(" + "))
            };
            if let Some(ref default) = ad.ty {
                format!(
                    "    type {}{}{} = {}{at_where_str};\n",
                    ai.name,
                    at_generics,
                    bounds,
                    default.to_source()
                )
            } else {
                format!(
                    "    type {}{}{}{at_where_str};\n",
                    ai.name, at_generics, bounds
                )
            }
        })
        .collect();

    // Private traits: emit body with associated types but skip methods and on_call wrappers
    if !is_public {
        let vis = "pub(crate) ";
        let body = assoc_types.join("");
        return if where_clause.is_empty() {
            format!("{vis}trait {}{}{} {{\n{body}}}", name, generics, supertraits)
        } else {
            format!(
                "{vis}trait {}{}{} {} {{\n{body}}}",
                name, generics, supertraits, where_clause
            )
        };
    }

    let methods: Vec<String> = t
        .methods
        .iter()
        .map(|&mid| {
            let mi = items.get(mid);
            let md = match &mi.kind {
                ItemKind::Method(md) => md,
                _ => return String::new(),
            };
            let name = &mi.name;
            let qualifiers = md.qualifiers.to_source_prefix();
            let method_generics = md.generics.to_source();
            let receiver_str = md.receiver.to_source();
            let params_str = md
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name, p.ty.to_source()))
                .collect::<Vec<_>>()
                .join(", ");
            let full_params = if receiver_str.is_empty() {
                params_str
            } else if params_str.is_empty() {
                receiver_str.to_string()
            } else {
                format!("{receiver_str}, {params_str}")
            };
            let ret_str = if md.return_type.is_unit() {
                String::new()
            } else {
                format!(" -> {}", md.return_type.to_source())
            };
            let method_where = md.generics.where_clause_to_source();
            let where_str = if method_where.is_empty() {
                String::new()
            } else {
                format!(" {method_where}")
            };
            format!(
                "    {qualifiers}fn {name}{method_generics}({full_params}){ret_str}{where_str};\n"
            )
        })
        .collect();

    let vis = if is_public { "pub " } else { "" };

    // on_call_* helpers are NOT placed in trait definitions — they're generated
    // as methods on each concrete type's impl block instead (via gen_method_wrappers).
    // Putting them here would break dyn-compatibility (E0038) and cause Self-sized
    // errors (E0277) since Self is ?Sized in trait context.

    if where_clause.is_empty() {
        format!(
            "{vis}trait {}{}{} {{\n{}{}}}",
            name,
            generics,
            supertraits,
            assoc_types.join(""),
            methods.join(""),
        )
    } else {
        format!(
            "{vis}trait {}{}{} {} {{\n{}{}}}",
            name,
            generics,
            supertraits,
            where_clause,
            assoc_types.join(""),
            methods.join(""),
        )
    }
}

/// Generate an impl block with mock dispatch bodies for all methods.
fn gen_impl_block(
    imp: &ImplData,
    items: &ItemStore,
    struct_data: Option<&StructData>,
    path: &ModPath,
    trackable: bool,
    target_is_private: bool,
) -> String {
    let struct_name = &imp.self_type_name;
    let all_public = !trackable;
    let is_trait_impl = imp.trait_name.is_some();

    let impl_generics = imp.generics.to_source();
    let where_clause = imp.generics.where_clause_to_source();
    let self_type_with_generics = imp.self_type.to_source();

    let impl_header = if let Some(ref trait_ref) = imp.trait_ref {
        format!(
            "impl{} {} for {}",
            impl_generics,
            trait_ref.to_source(),
            self_type_with_generics
        )
    } else {
        format!("impl{} {}", impl_generics, self_type_with_generics)
    };

    // Private trait impls: emit empty impl block (methods stripped)
    // For private trait impls, emit associated types but skip method bodies
    if imp.is_private_trait {
        let mut assoc_source = String::new();
        for &aid in &imp.associated_types {
            let ai = items.get(aid);
            if let ItemKind::AssociatedType(ref ad) = ai.kind {
                if let Some(ref ty) = ad.ty {
                    let at_generics = ad.generics.to_source();
                    assoc_source.push_str(&format!(
                        "    type {}{} = {};\n",
                        ai.name, at_generics, ty.to_source()
                    ));
                }
            }
        }
        return if where_clause.is_empty() {
            format!("{} {{\n{}}}\n", impl_header, assoc_source)
        } else {
            format!("{} {} {{\n{}}}\n", impl_header, where_clause, assoc_source)
        };
    }

    let mut methods_source = String::new();

    // Associated type bindings
    for &aid in &imp.associated_types {
        let ai = items.get(aid);
        if let ItemKind::AssociatedType(ref ad) = ai.kind {
            if let Some(ref ty) = ad.ty {
                let at_generics = ad.generics.to_source();
                let at_where = ad.generics.where_clause_to_source();
                let at_where_str = if at_where.is_empty() {
                    String::new()
                } else {
                    format!(" {at_where}")
                };
                methods_source.push_str(&format!(
                    "    type {}{} = {}{at_where_str};\n",
                    ai.name,
                    at_generics,
                    ty.to_source()
                ));
            }
        }
    }

    for &method_id in &imp.methods {
        let mi = items.get(method_id);
        let md = match &mi.kind {
            ItemKind::Method(md) => md,
            _ => continue,
        };
        let method_source = if is_constructor(&mi.name, md, struct_name) && !target_is_private {
            if let Some(sd) = struct_data {
                gen_constructor_body(
                    path,
                    struct_name,
                    &mi.name,
                    md,
                    &imp.methods,
                    items,
                    all_public,
                    sd,
                    is_trait_impl,
                )
            } else {
                gen_mock_method_body(
                    &path.mock_prefix(""),
                    struct_name,
                    &mi.name,
                    md,
                    trackable,
                    is_trait_impl,
                    &self_type_with_generics,
                    &imp.generics,
                )
            }
        } else {
            gen_mock_method_body(
                &path.mock_prefix(""),
                struct_name,
                &mi.name,
                md,
                trackable,
                is_trait_impl,
                &self_type_with_generics,
                &imp.generics,
            )
        };
        methods_source.push_str("    ");
        methods_source.push_str(&method_source);
        methods_source.push('\n');
    }

    if where_clause.is_empty() {
        format!("{} {{\n{}}}\n", impl_header, methods_source)
    } else {
        format!(
            "{} {} {{\n{}}}\n",
            impl_header, where_clause, methods_source
        )
    }
}
