//! Single-pass HIR-based analysis for the two-pass mock architecture.
//!
//! This module implements the **first pass** of the two-pass compilation strategy.
//! It runs `rustc` through full analysis to obtain the typed HIR, then walks the
//! public API surface — functions, structs, enums, traits, impls, and submodules —
//! collecting everything into a [`CrateApiModel`] using `TyCtxt` for fully-resolved
//! type information.
//!
//! All items are stored in a flat [`ItemStore`] and referenced by [`ItemId`].

use rustc_hir;
use rustc_middle::ty::TyCtxt;
use rustc_driver::Compilation;
use rustc_interface::interface::Compiler;

use crate::crate_api::*;
use crate::generics_model::*;
use crate::type_repr::{TypeRepr, TypePath, PrimitiveType, GenericArg};

/// The analysis pass — collects the crate's public API from the typed HIR
/// without modifying it.
pub struct AnalysisPass {
    crate_name: String,
    model: Option<CrateApiModel>,
}

impl AnalysisPass {
    pub fn new(crate_name: String) -> Self {
        Self { crate_name, model: None }
    }

    pub fn into_model(self) -> CrateApiModel {
        self.model.expect("analysis pass did not produce a model — was after_analysis called?")
    }
}

impl rustc_driver::Callbacks for AnalysisPass {
    fn after_analysis<'tcx>(
        &mut self,
        _compiler: &Compiler,
        tcx: TyCtxt<'tcx>,
    ) -> Compilation {
        log::debug!("AnalysisPass: collecting typed HIR API for crate '{}'", self.crate_name);

        let mut items = ItemStore::new();
        let root_id = collect_crate_api(tcx, &self.crate_name, &mut items);

        strip_module_prefixes(&mut items, root_id, &[]);

        // Resolve trackability after stripping so type names match item names
        resolve_all_trackability(&mut items, root_id);

        let api = CrateApiModel { crate_name: self.crate_name.clone(), items, root: root_id };

        let (structs, enums, functions, traits, impls) = api.count_by_kind();
        log::debug!("AnalysisPass: collected {} structs, {} enums, {} traits, {} functions, {} impls, {} total items",
            structs, enums, traits, functions, impls, api.items.len());

        self.model = Some(api);
        Compilation::Stop
    }
}
// ═══════════════════════════════════════════════════════════════════════════════
// Re-export map: DefId → public path, per module
// ═══════════════════════════════════════════════════════════════════════════════

use rustc_hir::def_id::DefId;

/// Per-module map from DefId to the public name that the module re-exports it as.
type ReexportMap = std::collections::HashMap<DefId, crate::type_repr::TypePath>;

/// Build a re-export map for a single module by scanning its `pub use` declarations.
/// `parent_map` is the parent module's map — used for fallback when a type isn't
/// re-exported in the current module.
fn build_module_reexport_map<'tcx>(
    tcx: TyCtxt<'tcx>,
    module_items: &[rustc_hir::ItemId],
    parent_map: &ReexportMap,
    module_path: &[String],
) -> ReexportMap {
    let mut map = parent_map.clone();

    for &item_id in module_items {
        let hir_node = tcx.hir_node(item_id.hir_id());
        let rustc_hir::Node::Item(item) = hir_node else { continue };
        let local_def_id = item.owner_id.def_id;
        let def_id = local_def_id.to_def_id();

        if !matches!(&item.kind, rustc_hir::ItemKind::Use(_)) { continue; }
        if !tcx.visibility(def_id).is_public() { continue; }

        let rustc_hir::ItemKind::Use(use_tree) = &item.kind else { continue };
        collect_use_tree_into_map(tcx, use_tree, &mut map, module_path);
    }

    map
}

/// Build a re-export map for the root module from free items.
fn build_root_reexport_map<'tcx>(tcx: TyCtxt<'tcx>) -> ReexportMap {
    let mut map = ReexportMap::new();

    for item_id in tcx.hir_crate_items(()).free_items() {
        let hir_node = tcx.hir_node(item_id.hir_id());
        let rustc_hir::Node::Item(item) = hir_node else { continue };
        let local_def_id = item.owner_id.def_id;
        let def_id = local_def_id.to_def_id();

        // Only root-level use items
        if tcx.local_parent(local_def_id) != rustc_hir::def_id::CRATE_DEF_ID { continue; }
        if !matches!(&item.kind, rustc_hir::ItemKind::Use(_)) { continue; }
        if !tcx.visibility(def_id).is_public() { continue; }

        let rustc_hir::ItemKind::Use(use_tree) = &item.kind else { continue };
        collect_use_tree_into_map(tcx, use_tree, &mut map, &[]);
    }

    map
}

/// Extract DefId → public name mappings from a use tree.
fn collect_use_tree_into_map<'tcx>(
    tcx: TyCtxt<'tcx>,
    use_tree: &rustc_hir::UseTree<'tcx>,
    map: &mut ReexportMap,
    module_path: &[String],
) {
    match &use_tree.kind {
        rustc_hir::UseKind::Single(ident) => {
            for per_ns_res in use_tree.prefix.res.iter() {
                let Some(res) = per_ns_res else { continue };
                let rustc_hir::def::Res::Def(_, target_def_id) = res else { continue };

                // Build the public path: crate:: + module_path + ident
                // Using crate:: prefix makes the path absolute and valid from any module depth
                let mut segments: Vec<String> = vec!["crate".to_string()];
                segments.extend(module_path.iter().cloned());
                segments.push(ident.name.to_string());
                let public_path = crate::type_repr::TypePath::new(segments);

                map.insert(*target_def_id, public_path);
            }
        }
        rustc_hir::UseKind::Nested { items } => {
            for (nested_tree, _, _) in items.iter() {
                collect_use_tree_into_map(tcx, nested_tree, map, module_path);
            }
        }
        rustc_hir::UseKind::Glob => {}
    }
}

/// Collect the public names exported by a use tree (for deduplication).
fn collect_reexported_names<'tcx>(
    use_tree: &rustc_hir::UseTree<'tcx>,
    names: &mut std::collections::HashSet<String>,
) {
    match &use_tree.kind {
        rustc_hir::UseKind::Single(ident) => {
            names.insert(ident.name.to_string());
        }
        rustc_hir::UseKind::Nested { items } => {
            for (nested_tree, _, _) in items.iter() {
                collect_reexported_names(nested_tree, names);
            }
        }
        rustc_hir::UseKind::Glob => {} // Can't enumerate glob exports statically
    }
}

/// Check if a use tree targets a local item that won't be resolvable in the mock.
/// Returns true if any target in the use tree is a local, private item that isn't
/// in the reexport map — meaning the mock won't have this item accessible.
/// This filters out imports like `use crate::config::RequestConfig` where RequestConfig
/// is a private type in the original crate that wasn't collected into the mock.
/// Check if a use tree imports any local trait (directly or in nested items).
fn imports_any_local_trait<'tcx>(tcx: TyCtxt<'tcx>, use_tree: &rustc_hir::UseTree<'tcx>) -> bool {
    for res in use_tree.prefix.res.iter() {
        if let Some(rustc_hir::def::Res::Def(
            rustc_hir::def::DefKind::Trait | rustc_hir::def::DefKind::TraitAlias,
            def_id
        )) = res {
            if def_id.is_local() { return true; }
        }
    }
    if let rustc_hir::UseKind::Nested { items } = &use_tree.kind {
        for (nested, _, _) in items.iter() {
            if imports_any_local_trait(tcx, nested) { return true; }
        }
    }
    false
}

fn use_tree_has_unresolvable_local_target<'tcx>(
    tcx: TyCtxt<'tcx>,
    use_tree: &rustc_hir::UseTree<'tcx>,
    reexport_map: &ReexportMap,
) -> bool {
    match &use_tree.kind {
        rustc_hir::UseKind::Single(_ident) => {
            for per_ns_res in use_tree.prefix.res.iter() {
                let Some(res) = per_ns_res else { continue };
                let rustc_hir::def::Res::Def(def_kind, target_def_id) = res else { continue };
                // External crate imports are always fine
                if !target_def_id.is_local() { return false; }
                // If it's in the reexport map, the mock has it accessible
                if reexport_map.contains_key(target_def_id) { return false; }
                // Public items are fine — they'll be in the mock
                if tcx.visibility(*target_def_id).is_public() { return false; }
                // Traits are kept if they are directly accessible — they may be needed for bounds/impls.
                // However, traits in private submodules that were only accessible via re-exports
                // in the original crate may not be accessible in the mock if the re-export is missing.
                if matches!(def_kind, rustc_hir::def::DefKind::Trait | rustc_hir::def::DefKind::TraitAlias) {
                    // If the trait is in the reexport map, it's accessible via the generated pub use
                    if reexport_map.contains_key(target_def_id) { return false; }
                    return false;
                }
                // Local, private, non-trait, not in reexport map → unresolvable
                return true;
            }
            // No resolution found — keep it (might be a macro or other special import)
            false
        }
        rustc_hir::UseKind::Nested { items } => {
            // If ANY nested target is unresolvable, skip the whole tree.
            // This is conservative but avoids partial imports that would fail.
            items.iter().any(|(nested_tree, _, _)| {
                use_tree_has_unresolvable_local_target(tcx, nested_tree, reexport_map)
            })
        }
        rustc_hir::UseKind::Glob => false, // glob imports — keep as-is
    }
}

/// Sanitize an `impl Trait` parameter name into a valid identifier.
/// Rust's AST lowering names these params with the full `impl Trait` text
/// (e.g., `"impl FnOnce() -> Url"`), which is not a valid identifier.
/// We convert it to a valid name like `_ImplFnOnceUrl`.
fn sanitize_type_param_name(name: &str) -> String {
    if !name.starts_with("impl ") {
        return name.to_string();
    }
    // Strip "impl ", then remove all non-alphanumeric chars
    let cleaned: String = name[5..]
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    format!("_Impl{}", cleaned)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Build TypeRepr from ty::Ty
// ═══════════════════════════════════════════════════════════════════════════════

/// Convert a `ty::Ty` from TyCtxt into a structured `TypeRepr`.
/// Uses the reexport map to resolve private module paths to public ones.
fn ty_to_type_repr_from_ty<'tcx>(
    tcx: TyCtxt<'tcx>,


    ty: rustc_middle::ty::Ty<'tcx>,
    reexport_map: &ReexportMap,
) -> TypeRepr {
    use rustc_middle::ty::TyKind;

    match ty.kind() {
        // Primitives
        TyKind::Bool => TypeRepr::Primitive(PrimitiveType::Bool),
        TyKind::Char => TypeRepr::Primitive(PrimitiveType::Char),
        TyKind::Str => TypeRepr::Primitive(PrimitiveType::Str),
        TyKind::Never => TypeRepr::Primitive(PrimitiveType::Never),
        TyKind::Int(int_ty) => TypeRepr::Primitive(match int_ty {
            rustc_middle::ty::IntTy::I8 => PrimitiveType::I8,
            rustc_middle::ty::IntTy::I16 => PrimitiveType::I16,
            rustc_middle::ty::IntTy::I32 => PrimitiveType::I32,
            rustc_middle::ty::IntTy::I64 => PrimitiveType::I64,
            rustc_middle::ty::IntTy::I128 => PrimitiveType::I128,
            rustc_middle::ty::IntTy::Isize => PrimitiveType::Isize,
        }),
        TyKind::Uint(uint_ty) => TypeRepr::Primitive(match uint_ty {
            rustc_middle::ty::UintTy::U8 => PrimitiveType::U8,
            rustc_middle::ty::UintTy::U16 => PrimitiveType::U16,
            rustc_middle::ty::UintTy::U32 => PrimitiveType::U32,
            rustc_middle::ty::UintTy::U64 => PrimitiveType::U64,
            rustc_middle::ty::UintTy::U128 => PrimitiveType::U128,
            rustc_middle::ty::UintTy::Usize => PrimitiveType::Usize,
        }),
        TyKind::Float(float_ty) => TypeRepr::Primitive(match float_ty {
            rustc_middle::ty::FloatTy::F32 => PrimitiveType::F32,
            rustc_middle::ty::FloatTy::F64 => PrimitiveType::F64,
            _ => return TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] },
        }),

        // Generic type parameter: T, U, etc.
        TyKind::Param(param_ty) => {
            TypeRepr::Named { path: TypePath::single(sanitize_type_param_name(&param_ty.name.to_string())), args: vec![] }
        }

        // ADT: structs, enums, unions with generic substitutions
        TyKind::Adt(adt_def, substs) => {
            let def_id = adt_def.did();

            // Resolve path from DefId
            let path = if let Some(public_path) = reexport_map.get(&def_id) {
                // Re-exported type — use the publicly-visible path (works for both local and external)
                public_path.clone()
            } else if def_id.is_local() {
                // Local type not in reexport map — use crate-relative path
                TypePath::from_str(&format!("crate::{}", tcx.def_path_str(def_id)))
            } else {
                // External crate type not re-exported
                let crate_name = tcx.crate_name(def_id.krate).to_string();
                let is_std = matches!(crate_name.as_str(), "std" | "core" | "alloc");
                if is_std {
                    // Std types: use Display which gives user-friendly paths
                    let displayed = format!("{}", ty);
                    let base = match displayed.find('<') {
                        Some(idx) => &displayed[..idx],
                        None => &displayed,
                    };
                    TypePath::from_str(base)
                } else {
                    // Other external crates: def_path_str already includes crate name
                    TypePath::from_str(&tcx.def_path_str(def_id))
                }
            };

            // Convert generic substitutions to GenericArgs.
            // Skip params that match their declared default (e.g., Global allocator
            // on Vec<T, A = Global>, Box<T, A = Global>, Arc<T, A = Global>, etc.)
            let generics_def = tcx.generics_of(def_id);
            let args: Vec<GenericArg> = substs.iter().enumerate().filter_map(|(i, arg)| {
                if let Some(param) = generics_def.own_params.get(i) {
                    if let Some(default_eb) = param.default_value(tcx) {
                        let default_arg = default_eb.instantiate(tcx, substs).skip_normalization();
                        if arg == default_arg {
                            return None; // matches declared default → omit
                        }
                    }
                }
                match arg.kind() {
                    rustc_middle::ty::GenericArgKind::Type(inner_ty) => {
                        Some(GenericArg::Type(ty_to_type_repr_from_ty(tcx, inner_ty, reexport_map)))
                    }
                    rustc_middle::ty::GenericArgKind::Lifetime(region) => {
                        let name = format!("{}", region);
                        if name.is_empty() { None }
                        else if name == "'_" {
                            // Preserve anonymous lifetimes as '_ — ADT types can't elide
                            // their lifetime params (unlike references where &T is valid)
                            Some(GenericArg::Lifetime(
                                crate::type_repr::Lifetime::new("_")
                            ))
                        } else {
                            Some(GenericArg::Lifetime(
                                crate::type_repr::Lifetime::new(name.trim_start_matches('\''))
                            ))
                        }
                    }
                    rustc_middle::ty::GenericArgKind::Const(ct) => {
                        Some(GenericArg::Const(format!("{}", ct)))
                    }
                }
            }).collect();

            TypeRepr::Named { path, args }
        }

        // References: &T, &mut T, &'a T
        TyKind::Ref(region, inner_ty, mutability) => {
            let lifetime = {
                let name = format!("{}", region);
                if name == "'_" || name.is_empty() { None }
                else { Some(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))) }
            };
            TypeRepr::Reference {
                lifetime,
                mutable: mutability.is_mut(),
                inner: Box::new(ty_to_type_repr_from_ty(tcx, *inner_ty, reexport_map)),
            }
        }

        // Tuples: (), (A,), (A, B)
        TyKind::Tuple(tys) => {
            TypeRepr::Tuple(
                tys.iter().map(|t| ty_to_type_repr_from_ty(tcx, t, reexport_map)).collect()
            )
        }

        // Slices: [T]
        TyKind::Slice(inner_ty) => {
            TypeRepr::Slice(Box::new(ty_to_type_repr_from_ty(tcx, *inner_ty, reexport_map)))
        }

        // Arrays: [T; N]
        TyKind::Array(inner_ty, len) => {
            TypeRepr::Array {
                element: Box::new(ty_to_type_repr_from_ty(tcx, *inner_ty, reexport_map)),
                length: crate::type_repr::ArrayLength::new(&format!("{}", len)),
            }
        }

        // Raw pointers: *const T, *mut T
        TyKind::RawPtr(inner_ty, mutability) => {
            TypeRepr::RawPointer {
                mutable: mutability.is_mut(),
                inner: Box::new(ty_to_type_repr_from_ty(tcx, *inner_ty, reexport_map)),
            }
        }

        // Trait objects: dyn Trait + Send + 'static
        TyKind::Dynamic(predicates, region) => {
            let mut bounds: Vec<TypeRepr> = Vec::new();
            for pred in predicates.iter() {
                let pred = pred.skip_binder();
                match pred {
                    rustc_middle::ty::ExistentialPredicate::Trait(trait_ref) => {
                        let trait_def_id = trait_ref.def_id;
                        let trait_name = tcx.item_name(trait_def_id).to_string();

                        // Fn-family traits get sugar syntax: Fn(A, B) -> C
                        let fn_kind = match trait_name.as_str() {
                            "Fn" => Some(crate::type_repr::FnTraitKind::Fn),
                            "FnMut" => Some(crate::type_repr::FnTraitKind::FnMut),
                            "FnOnce" => Some(crate::type_repr::FnTraitKind::FnOnce),
                            _ => None,
                        };

                        if let Some(kind) = fn_kind {
                            // Extract param types from the first generic arg (a tuple)
                            let params: Vec<TypeRepr> = trait_ref.args.iter().filter_map(|arg| {
                                match arg.kind() {
                                    rustc_middle::ty::GenericArgKind::Type(t) => {
                                        // The first type arg is a tuple of params
                                        if let TyKind::Tuple(tys) = t.kind() {
                                            Some(tys.iter().map(|p| ty_to_type_repr_from_ty(tcx, p, reexport_map)).collect::<Vec<_>>())
                                        } else {
                                            Some(vec![ty_to_type_repr_from_ty(tcx, t, reexport_map)])
                                        }
                                    }
                                    _ => None,
                                }
                            }).flatten().collect();
                            // Output type comes from the Projection predicate (Output = T), added later
                            bounds.push(TypeRepr::FnTrait {
                                kind,
                                params,
                                return_type: Box::new(TypeRepr::unit()), // placeholder, updated by Projection
                            });
                        } else {
                            let path = if let Some(public_path) = reexport_map.get(&trait_def_id) {
                                public_path.clone()
                            } else if trait_def_id.is_local() {
                                TypePath::from_str(&format!("crate::{}", tcx.def_path_str(trait_def_id)))
                            } else {
                                TypePath::from_str(&tcx.def_path_str(trait_def_id))
                            };
                            let args: Vec<GenericArg> = trait_ref.args.iter().filter_map(|arg| {
                                match arg.kind() {
                                    rustc_middle::ty::GenericArgKind::Type(t) =>
                                        Some(GenericArg::Type(ty_to_type_repr_from_ty(tcx, t, reexport_map))),
                                    _ => None,
                                }
                            }).collect();
                            bounds.push(TypeRepr::Named { path, args });
                        }
                    }
                    rustc_middle::ty::ExistentialPredicate::Projection(proj) => {
                        let assoc_name = tcx.item_name(proj.def_id).to_string();
                        let term_ty = match proj.term.kind() {
                            rustc_middle::ty::TermKind::Ty(t) => ty_to_type_repr_from_ty(tcx, t, reexport_map),
                            _ => TypeRepr::Named { path: TypePath::single(format!("{}", proj.term)), args: vec![] },
                        };
                        // For FnTrait bounds, "Output" sets the return type
                        if let Some(last) = bounds.last_mut() {
                            match last {
                                TypeRepr::FnTrait { return_type, .. } if assoc_name == "Output" => {
                                    *return_type = Box::new(term_ty);
                                }
                                TypeRepr::Named { args, .. } => {
                                    args.push(GenericArg::Binding(assoc_name, term_ty));
                                }
                                _ => {}
                            }
                        }
                    }
                    rustc_middle::ty::ExistentialPredicate::AutoTrait(def_id) => {
                        let path = TypePath::from_str(&tcx.def_path_str(def_id));
                        bounds.push(TypeRepr::Named { path, args: vec![] });
                    }
                }
            }
            let lifetime = {
                let name = format!("{}", region);
                if name == "'_" || name.is_empty() { None }
                else { Some(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))) }
            };
            if bounds.is_empty() {
                TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] }
            } else {
                let first_bound = Box::new(bounds.remove(0));
                TypeRepr::DynTrait { first_bound, additional_bounds: bounds, lifetime }
            }
        }

        // Opaque types: impl Trait (from return position or type aliases)
        TyKind::Alias(_, alias_ty) if matches!(alias_ty.kind, rustc_middle::ty::AliasTyKind::Opaque { .. }) => {
            // Get the opaque type's bounds
            let opaque_def_id = match alias_ty.kind {
                rustc_middle::ty::AliasTyKind::Opaque { def_id } => def_id,
                _ => unreachable!(),
            };
            let bounds_data = tcx.explicit_item_bounds(opaque_def_id);
            let mut trait_bounds: Vec<TypeRepr> = Vec::new();
            for (clause, _) in bounds_data.skip_binder() {
                if let Some(proj) = clause.as_projection_clause() {
                    let proj = proj.skip_binder();
                    // This is a trait bound like Future<Output = T>
                    let trait_def_id = tcx.parent(proj.def_id());
                    let path = TypePath::from_str(&tcx.def_path_str(trait_def_id));
                    let assoc_name = tcx.item_name(proj.def_id()).to_string();
                    let term_ty = match proj.term.kind() {
                        rustc_middle::ty::TermKind::Ty(t) => {
                            ty_to_type_repr_from_ty(tcx, t, reexport_map)
                        }
                        _ => TypeRepr::Named { path: TypePath::single(format!("{}", proj.term)), args: vec![] },
                    };
                    // Find or create the trait bound and add the associated type binding
                    let existing = trait_bounds.iter_mut().find(|b| {
                        matches!(b, TypeRepr::Named { path: p, .. } if p.to_source() == path.to_source())
                    });
                    if let Some(TypeRepr::Named { args, .. }) = existing {
                        args.push(GenericArg::Binding(assoc_name, term_ty));
                    } else {
                        trait_bounds.push(TypeRepr::Named {
                            path,
                            args: vec![GenericArg::Binding(assoc_name, term_ty)],
                        });
                    }
                } else if let Some(trait_pred) = clause.as_trait_clause() {
                    let trait_pred = trait_pred.skip_binder();
                    let trait_def_id = trait_pred.def_id();
                    // Skip Self bound (the opaque type itself)
                    if tcx.def_path_str(trait_def_id).ends_with("Sized") { continue; }
                    let path = TypePath::from_str(&tcx.def_path_str(trait_def_id));
                    if !trait_bounds.iter().any(|b| matches!(b, TypeRepr::Named { path: p, .. } if p.to_source() == path.to_source())) {
                        trait_bounds.push(TypeRepr::Named { path, args: vec![] });
                    }
                }
            }
            if trait_bounds.is_empty() {
                TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] }
            } else {
                let first_bound = Box::new(trait_bounds.remove(0));
                TypeRepr::ImplTrait { first_bound, additional_bounds: trait_bounds }
            }
        }

        // Projection types: <T as Trait>::AssocType
        TyKind::Alias(_, alias_ty) => {
            match &alias_ty.kind {
                rustc_middle::ty::AliasTyKind::Projection { def_id } => {
                    // Get the associated type name
                    let assoc_name = tcx.item_name(*def_id).to_string();
                    // Get the trait that owns this associated type
                    let trait_def_id = tcx.parent(*def_id);
                    let trait_path = if let Some(public_path) = reexport_map.get(&trait_def_id) {
                        public_path.clone()
                    } else if trait_def_id.is_local() {
                        TypePath::from_str(&format!("crate::{}", tcx.def_path_str(trait_def_id)))
                    } else {
                        TypePath::from_str(&tcx.def_path_str(trait_def_id))
                    };
                    // Get the Self type from the first generic arg
                    let self_ty = alias_ty.args.iter().find_map(|arg| {
                        match arg.kind() {
                            rustc_middle::ty::GenericArgKind::Type(t) => Some(t),
                            _ => None,
                        }
                    });
                    if let Some(self_ty) = self_ty {
                        let self_repr = ty_to_type_repr_from_ty(tcx, self_ty, reexport_map);
                        // Collect additional trait generic args (skip the first which is Self)
                        let trait_args: Vec<GenericArg> = alias_ty.args.iter().skip(1).filter_map(|arg| {
                            match arg.kind() {
                                rustc_middle::ty::GenericArgKind::Type(t) =>
                                    Some(GenericArg::Type(ty_to_type_repr_from_ty(tcx, t, reexport_map))),
                                rustc_middle::ty::GenericArgKind::Lifetime(region) => {
                                    let name = format!("{}", region);
                                    if name.is_empty() { None }
                                    else if name == "'_" {
                                        Some(GenericArg::Lifetime(crate::type_repr::Lifetime::new("_")))
                                    } else {
                                        Some(GenericArg::Lifetime(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))))
                                    }
                                }
                                rustc_middle::ty::GenericArgKind::Const(ct) =>
                                    Some(GenericArg::Const(format!("{}", ct))),
                            }
                        }).collect();
                        TypeRepr::Projection {
                            self_ty: Box::new(self_repr),
                            trait_path,
                            trait_args,
                            assoc_name,
                        }
                    } else {
                        TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] }
                    }
                }
                _ => {
                    // Other alias kinds (Free, Inherent) — use Display
                    TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] }
                }
            }
        }

        // Function pointers: fn(A, B) -> C
        TyKind::FnPtr(sig_tys, header) => {
            let sig = sig_tys.skip_binder();
            let params: Vec<TypeRepr> = sig.inputs().iter()
                .map(|t| ty_to_type_repr_from_ty(tcx, *t, reexport_map))
                .collect();
            let return_type = Box::new(if sig.output().is_unit() {
                TypeRepr::unit()
            } else {
                ty_to_type_repr_from_ty(tcx, sig.output(), reexport_map)
            });
            TypeRepr::FnPointer {
                params,
                return_type,
                is_unsafe: header.safety().is_unsafe(),
                abi: if header.abi().name() == "Rust" { None } else { Some(crate::type_repr::Abi::new(header.abi().name())) },
            }
        }

        // Anything truly unhandled
        _ => {
            log::warn!("ty_to_type_repr_from_ty: unhandled TyKind, using Display fallback: {}", ty);
            TypeRepr::Named { path: TypePath::single(format!("{}", ty)), args: vec![] }
        }
    }
}

/// Convert an HIR `Ty` into a structured `TypeRepr`.
fn hir_ty_to_type_repr<'tcx>(
    tcx: TyCtxt<'tcx>,
    hir_ty: &rustc_hir::Ty<'tcx>,
    reexport_map: &ReexportMap,
) -> TypeRepr {
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;

    match &hir_ty.kind {
        rustc_hir::TyKind::Path(qpath) => {
            match qpath {
                rustc_hir::QPath::Resolved(opt_self_ty, path) => {
                    if let rustc_hir::def::Res::Def(def_kind, def_id) = path.res {
                        // Associated types with a qualifying self type: <K as TryFrom<V>>::Error
                        if matches!(def_kind, rustc_hir::def::DefKind::AssocTy) {
                            if let Some(self_hir_ty) = opt_self_ty {
                                let self_ty = hir_ty_to_type_repr(tcx, self_hir_ty, reexport_map);
                                // The path has segments like [TryFrom, Error] — the trait is all but last, assoc is last
                                let assoc_name = path.segments.last().map(|s| s.ident.name.to_string()).unwrap_or_default();
                                // Get the trait DefId from the parent of the associated type
                                let trait_def_id = tcx.parent(def_id);
                                let trait_path = TypePath::from_str(&tcx.def_path_str(trait_def_id));
                                // Extract generic args from the trait segment (second-to-last)
                                let trait_args = if path.segments.len() >= 2 {
                                    extract_hir_generic_args(tcx, &path.segments[path.segments.len() - 2], reexport_map)
                                } else {
                                    vec![]
                                };
                                return TypeRepr::Projection {
                                    self_ty: Box::new(self_ty),
                                    trait_path,
                                    trait_args,
                                    assoc_name,
                                };
                            }
                        }
                        // Type parameters (T, U, etc.) — just use the name
                        if matches!(def_kind, rustc_hir::def::DefKind::TyParam) {
                            let name = path.segments.last().map(|s| sanitize_type_param_name(&s.ident.name.to_string())).unwrap_or_default();
                            return TypeRepr::Named { path: TypePath::single(name), args: vec![] };
                        }
                        // Check reexport map first — gives publicly-visible path
                        // (same logic as ty_to_type_repr_from_ty for ADT types)
                        let type_path = if let Some(public_path) = reexport_map.get(&def_id) {
                            public_path.clone()
                        } else if def_id.is_local() {
                            // Prepend crate:: so the path resolves from any module depth
                            TypePath::from_str(&format!("crate::{}", tcx.def_path_str(def_id)))
                        } else {
                            TypePath::from_str(&tcx.def_path_str(def_id))
                        };
                        let args = path.segments.last()
                            .map(|seg| extract_hir_generic_args(tcx, seg, reexport_map))
                            .unwrap_or_default();
                        TypeRepr::Named { path: type_path, args }
                    } else if let rustc_hir::def::Res::SelfTyAlias { .. } | rustc_hir::def::Res::SelfTyParam { .. } = path.res {
                        TypeRepr::SelfType
                    } else {
                        let name = path.segments.iter().map(|s| s.ident.name.to_string()).collect::<Vec<_>>().join("::");
                        match name.as_str() {
                            "bool" => TypeRepr::Primitive(PrimitiveType::Bool),
                            "char" => TypeRepr::Primitive(PrimitiveType::Char),
                            "str" => TypeRepr::Primitive(PrimitiveType::Str),
                            "i8" => TypeRepr::Primitive(PrimitiveType::I8), "i16" => TypeRepr::Primitive(PrimitiveType::I16),
                            "i32" => TypeRepr::Primitive(PrimitiveType::I32), "i64" => TypeRepr::Primitive(PrimitiveType::I64),
                            "i128" => TypeRepr::Primitive(PrimitiveType::I128), "isize" => TypeRepr::Primitive(PrimitiveType::Isize),
                            "u8" => TypeRepr::Primitive(PrimitiveType::U8), "u16" => TypeRepr::Primitive(PrimitiveType::U16),
                            "u32" => TypeRepr::Primitive(PrimitiveType::U32), "u64" => TypeRepr::Primitive(PrimitiveType::U64),
                            "u128" => TypeRepr::Primitive(PrimitiveType::U128), "usize" => TypeRepr::Primitive(PrimitiveType::Usize),
                            "f32" => TypeRepr::Primitive(PrimitiveType::F32), "f64" => TypeRepr::Primitive(PrimitiveType::F64),
                            _ => TypeRepr::Named { path: TypePath::from_str(&name), args: vec![] },
                        }
                    }
                }
                rustc_hir::QPath::TypeRelative(self_hir_ty, segment) => {
                    // Type-relative path: <T>::AssocType or <T as Trait>::AssocType
                    let self_ty = hir_ty_to_type_repr(tcx, self_hir_ty, reexport_map);
                    let assoc_name = segment.ident.name.to_string();
                    // Try to resolve the trait from the associated type's parent
                    if let Some(def_id) = segment.res.opt_def_id() {
                        let trait_def_id = tcx.parent(def_id);
                        if tcx.def_kind(trait_def_id) == rustc_hir::def::DefKind::Trait {
                            let trait_path = TypePath::from_str(&tcx.def_path_str(trait_def_id));
                            let trait_args = extract_hir_generic_args(tcx, segment, reexport_map);
                            return TypeRepr::Projection {
                                self_ty: Box::new(self_ty),
                                trait_path,
                                trait_args,
                                assoc_name,
                            };
                        }
                    }
                    // Fallback: use pretty-printer
                    TypeRepr::Named {
                        path: TypePath::single(rustc_hir_pretty::ty_to_string(ann, hir_ty)),
                        args: vec![],
                    }
                }
                _ => {
                    TypeRepr::Named {
                        path: TypePath::single(rustc_hir_pretty::ty_to_string(ann, hir_ty)),
                        args: vec![],
                    }
                }
            }
        }
        rustc_hir::TyKind::Ref(lifetime, inner_ty, mutability) => {
            let lt = {
                let name = lifetime.ident.name.to_string();
                if name == "'_" || name == "''" { None }
                else {
                    let n = if name.starts_with('\'') { name } else { format!("'{}", name) };
                    Some(crate::type_repr::Lifetime::new(n.trim_start_matches('\'')))
                }
            };
            TypeRepr::Reference {
                lifetime: lt,
                mutable: mutability.is_mut(),
                inner: Box::new(hir_ty_to_type_repr(tcx, inner_ty, reexport_map)),
            }
        }
        rustc_hir::TyKind::Slice(inner) => {
            TypeRepr::Slice(Box::new(hir_ty_to_type_repr(tcx, inner, reexport_map)))
        }
        rustc_hir::TyKind::Tup(elements) => {
            TypeRepr::Tuple(elements.iter().map(|e| hir_ty_to_type_repr(tcx, e, reexport_map)).collect())
        }
        rustc_hir::TyKind::Ptr(inner, mutability) => {
            TypeRepr::RawPointer {
                mutable: mutability.is_mut(),
                inner: Box::new(hir_ty_to_type_repr(tcx, inner, reexport_map)),
            }
        }
        rustc_hir::TyKind::Never => TypeRepr::Primitive(PrimitiveType::Never),

        rustc_hir::TyKind::FnPtr(fn_ptr_ty) => {
            let decl = fn_ptr_ty.decl;
            let params: Vec<TypeRepr> = decl.inputs.iter()
                .map(|input| hir_ty_to_type_repr(tcx, input, reexport_map))
                .collect();
            let return_type = Box::new(match &decl.output {
                rustc_hir::FnRetTy::DefaultReturn(_) => TypeRepr::unit(),
                rustc_hir::FnRetTy::Return(ty) => hir_ty_to_type_repr(tcx, ty, reexport_map),
            });
            TypeRepr::FnPointer {
                params,
                return_type,
                is_unsafe: fn_ptr_ty.safety.is_unsafe(),
                abi: if fn_ptr_ty.abi.name() == "Rust" { None }
                     else { Some(crate::type_repr::Abi::new(fn_ptr_ty.abi.name())) },
            }
        }

        rustc_hir::TyKind::TraitObject(bounds, tagged_lifetime) => {
            let hir_ctx2: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
            let ann2: &dyn rustc_hir_pretty::PpAnn = &hir_ctx2;
            let mut trait_bounds: Vec<TypeRepr> = bounds.iter().map(|poly_ref| {
                let segments = &poly_ref.trait_ref.path.segments;
                // Resolve trait path via DefId when available
                let path_vec = if let rustc_hir::def::Res::Def(_, def_id) = poly_ref.trait_ref.path.res {
                    if let Some(public_path) = reexport_map.get(&def_id) {
                        public_path.segments.clone()
                    } else if def_id.is_local() {
                        // Prepend crate:: so the path resolves from any module depth
                        TypePath::from_str(&format!("crate::{}", tcx.def_path_str(def_id))).segments
                    } else {
                        TypePath::from_str(&tcx.def_path_str(def_id)).segments
                    }
                } else {
                    segments.iter().map(|s| s.ident.name.to_string()).collect()
                };
                let args = segments.last()
                    .map(|seg| extract_hir_generic_args(tcx, seg, reexport_map))
                    .unwrap_or_default();
                TypeRepr::Named { path: TypePath::new(path_vec), args }
            }).collect();
            let lifetime = {
                let lt = tagged_lifetime.pointer();
                let name = lt.ident.name.to_string();
                if name == "'_" || name.is_empty() { None }
                else {
                    let n = if name.starts_with('\'') { name } else { format!("'{}", name) };
                    Some(crate::type_repr::Lifetime::new(n.trim_start_matches('\'')))
                }
            };
            if trait_bounds.is_empty() {
                TypeRepr::Named { path: TypePath::single(rustc_hir_pretty::ty_to_string(ann2, hir_ty)), args: vec![] }
            } else {
                let first_bound = Box::new(trait_bounds.remove(0));
                TypeRepr::DynTrait { first_bound, additional_bounds: trait_bounds, lifetime }
            }
        }

        rustc_hir::TyKind::Array(elem, len) => {
            let len_str = match len.kind {
                rustc_hir::ConstArgKind::Anon(anon) => {
                    let body = tcx.hir_body(anon.body);
                    rustc_hir_pretty::expr_to_string(ann, body.value)
                }
                rustc_hir::ConstArgKind::Path(ref qpath) => {
                    rustc_hir_pretty::qpath_to_string(ann, qpath)
                }
                _ => format!("{:?}", len.kind),
            };
            TypeRepr::Array {
                element: Box::new(hir_ty_to_type_repr(tcx, elem, reexport_map)),
                length: crate::type_repr::ArrayLength::new(&len_str),
            }
        }

        _ => {
            log::warn!("hir_ty_to_type_repr: unhandled HIR TyKind: {}", rustc_hir_pretty::ty_to_string(ann, hir_ty));
            TypeRepr::Named {
                path: TypePath::single(rustc_hir_pretty::ty_to_string(ann, hir_ty)),
                args: vec![],
            }
        }
    }
}

/// Extract generic args from an HIR path segment using the reexport map.
fn extract_hir_generic_args<'tcx>(
    tcx: TyCtxt<'tcx>,
    segment: &rustc_hir::PathSegment<'tcx>,
    reexport_map: &ReexportMap,
) -> Vec<GenericArg> {
    let Some(args) = segment.args else { return vec![] };
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;
    let mut result = Vec::new();
    for arg in args.args {
        match arg {
            rustc_hir::GenericArg::Type(ty) => {
                result.push(GenericArg::Type(hir_ty_to_type_repr(tcx, ty.as_unambig_ty(), reexport_map)));
            }
            rustc_hir::GenericArg::Lifetime(lt) => {
                let name = lt.ident.name.to_string();
                if name != "'_" {
                    result.push(GenericArg::Lifetime(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))));
                } else {
                    // Preserve anonymous lifetimes as '_ — ADT types can't elide
                    // their lifetime params (e.g., ReqRep<'_> can't be written as ReqRep)
                    result.push(GenericArg::Lifetime(crate::type_repr::Lifetime::new("_")));
                }
            }
            rustc_hir::GenericArg::Const(ct) => {
                let const_str = match ct.as_unambig_ct().kind {
                    rustc_hir::ConstArgKind::Anon(anon) => {
                        let body = tcx.hir_body(anon.body);
                        rustc_hir_pretty::expr_to_string(ann, body.value)
                    }
                    rustc_hir::ConstArgKind::Path(ref qpath) => {
                        rustc_hir_pretty::qpath_to_string(ann, qpath)
                    }
                    _ => format!("{:?}", ct.as_unambig_ct().kind),
                };
                result.push(GenericArg::Const(const_str));
            }
            _ => {}
        }
    }
    for c in args.constraints {
        match &c.kind {
            rustc_hir::AssocItemConstraintKind::Equality { term } => {
                if let rustc_hir::Term::Ty(ty) = term {
                    result.push(GenericArg::Binding(
                        c.ident.name.to_string(),
                        hir_ty_to_type_repr(tcx, ty, reexport_map),
                    ));
                }
            }
            rustc_hir::AssocItemConstraintKind::Bound { bounds } => {
                let bound_strs: Vec<String> = bounds.iter()
                    .filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map))
                    .map(|b| b.to_source())
                    .collect();
                if !bound_strs.is_empty() {
                    result.push(GenericArg::BoundConstraint(c.ident.name.to_string(), bound_strs.join(" + ")));
                }
            }
        }
    }
    result
}

// ═══════════════════════════════════════════════════════════════════════════════
// Top-level collection
// ═══════════════════════════════════════════════════════════════════════════════

fn collect_crate_api<'tcx>(tcx: TyCtxt<'tcx>, crate_name: &str, items: &mut ItemStore) -> ItemId {
    let root_id = items.alloc(crate_name, Visibility::Public, ItemKind::Module(ModuleData { children: Vec::new(), use_statements: Vec::new() }));
    let mut children = Vec::new();

    // Build the root module's re-export map
    let reexport_map = build_root_reexport_map(tcx);

    // Pass 1: type defs, traits, functions, submodules
    for item_id in tcx.hir_crate_items(()).free_items() {
        let item = tcx.hir_node(item_id.hir_id());
        let rustc_hir::Node::Item(item) = item else { continue };
        let local_def_id = item.owner_id.def_id;
        let def_id = local_def_id.to_def_id();

        if tcx.local_parent(local_def_id) != rustc_hir::def_id::CRATE_DEF_ID { continue; }

        let is_impl = matches!(item.kind, rustc_hir::ItemKind::Impl(_));
        let is_trait = matches!(item.kind, rustc_hir::ItemKind::Trait { .. });
        let is_mod = matches!(item.kind, rustc_hir::ItemKind::Mod(..));
        let is_type_def = matches!(item.kind, rustc_hir::ItemKind::Struct(..) | rustc_hir::ItemKind::Enum(..) | rustc_hir::ItemKind::TyAlias(..));
        // Collect impls, traits, modules, and type definitions regardless of visibility.
        // Private types are needed when public API types reference them (e.g., PhantomData fields,
        // generic bounds). Unused private types are pruned during code generation.
        if !is_impl && !is_trait && !is_mod && !is_type_def && !tcx.visibility(def_id).is_public() { continue; }

        match &item.kind {
            rustc_hir::ItemKind::Fn { sig, body, .. } => {
                if let Some(id) = collect_function(tcx, def_id, sig, *body, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Struct(_ident, _generics, vd) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_struct(tcx, def_id, &name, vd, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Enum(_ident, _generics, ed) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_enum(tcx, def_id, &name, ed, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Trait { ident, items: ti, bounds, .. } => {
                let name = ident.name.to_string();
                if let Some(id) = collect_trait(tcx, def_id, &name, ti, bounds, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::TyAlias(_ident, generics, hir_ty) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_type_alias(tcx, def_id, &name, generics, hir_ty, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Mod(_ident, md) => {
                let name = tcx.item_name(def_id).to_string();
                children.push(collect_module(tcx, &name, def_id, md, items, &reexport_map));
            }
            _ => {}
        }
    }

    // Pass 1b: collect publicly re-exported types from private modules.
    // The reexport map tells us which DefIds are re-exported publicly.
    // For any that weren't already collected (because they're in private modules),
    // collect them now using their public re-export name.
    // collect_reexported_types is no longer needed — private modules are now
    // collected directly, so re-exported types are already in the model.

    // Pass 2: impl blocks
    let (known_types, known_traits) = known_types_and_traits(items, &children);
    collect_impls_from_iter(
        tcx, items, &known_types, &known_traits, &mut children,
        IterSource::Root,
        &reexport_map,
    );

    // Pass 3: populate derived_traits on structs/enums from derived impl blocks
    populate_derived_traits(items, &children);

    // Pass 4: Generate `pub use` re-exports at the crate root.
    // The reexport map maps DefId → TypePath (e.g., crate::Proxy).
    // For root-level re-exports (crate::X), we need actual `pub use` statements
    // so that `crate::X` resolves in the generated code.
    // However, some of the original crate's `pub use` statements may also be retained
    // in the scaffolding (crate_intercept.rs keeps Use items). To avoid E0252 duplicates,
    // we strip scaffolding pub use in crate_intercept.rs. So we can generate unconditionally.
    let mut root_reexports: Vec<String> = Vec::new();
    // Module-level reexports: keyed by module path segments (e.g., ["dns"] for crate::dns::Resolve)
    let mut module_reexports: std::collections::HashMap<Vec<String>, Vec<String>> = std::collections::HashMap::new();
    for (def_id, public_path) in &reexport_map {
        if public_path.segments.len() >= 2 && public_path.segments[0] == "crate" {
            let internal_path = tcx.def_path_str(*def_id);
            if !internal_path.contains("::") { continue; }
            let public_name = public_path.segments.last().unwrap();
            let type_name_in_path = internal_path.rsplit("::").next().unwrap_or(&internal_path);
            let use_stmt = if type_name_in_path == public_name.as_str() {
                format!("pub use {};", internal_path)
            } else {
                format!("pub use {} as {};", internal_path, public_name)
            };

            if public_path.segments.len() == 2 {
                // Root-level: crate::X
                root_reexports.push(use_stmt);
            } else {
                // Module-level: crate::dns::Resolve → module ["dns"]
                let mod_segments: Vec<String> = public_path.segments[1..public_path.segments.len()-1].to_vec();
                module_reexports.entry(mod_segments).or_default().push(use_stmt);
            }
        }
    }
    root_reexports.sort();
    root_reexports.dedup();

    set_module_children(items, root_id, children);

    // Store the generated re-export use statements on the root module
    if !root_reexports.is_empty() {
        if let ItemKind::Module(ref mut m) = items.get_mut(root_id).kind {
            m.use_statements.extend(root_reexports);
        }
    }

    // Store module-level re-exports on child modules
    for (mod_segments, reexports) in module_reexports {
        // Find the child module matching the path segments
        fn find_module(items: &ItemStore, parent_id: ItemId, segments: &[String]) -> Option<ItemId> {
            if segments.is_empty() { return Some(parent_id); }
            let children = match &items.get(parent_id).kind {
                ItemKind::Module(m) => m.children.clone(),
                _ => return None,
            };
            for &cid in &children {
                let ci = items.get(cid);
                if ci.name == segments[0] {
                    if let ItemKind::Module(_) = ci.kind {
                        return find_module(items, cid, &segments[1..]);
                    }
                }
            }
            None
        }
        if let Some(mod_id) = find_module(items, root_id, &mod_segments) {
            let mut deduped = reexports;
            deduped.sort();
            deduped.dedup();
            if let ItemKind::Module(ref mut m) = items.get_mut(mod_id).kind {
                m.use_statements.extend(deduped);
            }
        }
    }

    root_id
}

fn collect_module<'tcx>(tcx: TyCtxt<'tcx>, name: &str, mod_def_id: rustc_hir::def_id::DefId, mod_data: &rustc_hir::Mod<'tcx>, items: &mut ItemStore, parent_reexport_map: &ReexportMap) -> ItemId {
    let is_public_module = tcx.visibility(mod_def_id).is_public();
    let vis = if is_public_module { Visibility::Public } else { Visibility::Private };
    let mod_id = items.alloc(name, vis, ItemKind::Module(ModuleData { children: Vec::new(), use_statements: Vec::new() }));
    let mut children = Vec::new();

    // Build this module's reexport map, inheriting from parent
    let reexport_map = build_module_reexport_map(tcx, mod_data.item_ids, parent_reexport_map, &[name.to_string()]);

    // Collect use statements for this module — filter out imports that target
    // local items which are private and not re-exported, since these reference
    // internal types from the original crate that the mock doesn't reproduce.
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;
    let mut use_statements = Vec::new();
    for &item_id in mod_data.item_ids {
        let hir_node = tcx.hir_node(item_id.hir_id());
        if let rustc_hir::Node::Item(item) = hir_node {
            if let rustc_hir::ItemKind::Use(use_tree) = &item.kind {
                if use_tree_has_unresolvable_local_target(tcx, use_tree, &reexport_map) {
                    continue;
                }
                let mut stmt = rustc_hir_pretty::item_to_string(ann, item);
                // If the import includes a trait from a local submodule that may be needed
                // by other modules (via crate::mod::Trait), ensure it's pub(crate) visible.
                // Without this, `use crate::dns::Resolve` from other modules fails (E0603).
                if !stmt.starts_with("pub ") {
                    let imports_local_trait = imports_any_local_trait(tcx, use_tree);
                    if imports_local_trait {
                        stmt = format!("pub(crate) {}", stmt);
                    }
                }
                use_statements.push(stmt);
            }
        }
    }

    for &item_id in mod_data.item_ids {
        let item = tcx.hir_node(item_id.hir_id());
        let rustc_hir::Node::Item(item) = item else { continue };
        let def_id = item.owner_id.def_id.to_def_id();

        let is_impl = matches!(item.kind, rustc_hir::ItemKind::Impl(_));
        let is_trait = matches!(item.kind, rustc_hir::ItemKind::Trait { .. });
        let is_mod = matches!(item.kind, rustc_hir::ItemKind::Mod(..));
        let is_type_def = matches!(item.kind, rustc_hir::ItemKind::Struct(..) | rustc_hir::ItemKind::Enum(..) | rustc_hir::ItemKind::TyAlias(..));
        // Collect type definitions regardless of visibility — private types may be
        // referenced by public API types. Unused private types are pruned in codegen.
        if !is_impl && !is_trait && !is_mod && !is_type_def && !tcx.visibility(def_id).is_public() { continue; }

        // In private modules, skip functions — only keep type definitions, impls, and submodules
        if !is_public_module && matches!(item.kind, rustc_hir::ItemKind::Fn { .. }) {
            continue;
        }

        match &item.kind {
            rustc_hir::ItemKind::Fn { sig, body, .. } => {
                if let Some(id) = collect_function(tcx, def_id, sig, *body, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Struct(_ident, _generics, vd) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_struct(tcx, def_id, &name, vd, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Enum(_ident, _generics, ed) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_enum(tcx, def_id, &name, ed, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Trait { ident, items: ti, bounds, .. } => {
                let name = ident.name.to_string();
                if let Some(id) = collect_trait(tcx, def_id, &name, ti, bounds, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::TyAlias(_ident, generics, hir_ty) => {
                let name = tcx.item_name(def_id).to_string();
                if let Some(id) = collect_type_alias(tcx, def_id, &name, generics, hir_ty, items, &reexport_map) { children.push(id); }
            }
            rustc_hir::ItemKind::Mod(_ident, sub) => {
                let name = tcx.item_name(def_id).to_string();
                children.push(collect_module(tcx, &name, def_id, sub, items, &reexport_map));
            }
            _ => {}
        }
    }

    let (known_types, known_traits) = known_types_and_traits(items, &children);
    collect_impls_from_iter(
        tcx, items, &known_types, &known_traits, &mut children,
        IterSource::Submodule(mod_data),
        &reexport_map,
    );

    populate_derived_traits(items, &children);

    set_module_children(items, mod_id, children);

    // Store use statements on the module
    if let ItemKind::Module(ref mut m) = items.get_mut(mod_id).kind {
        m.use_statements = use_statements;
    }

    mod_id
}

fn set_module_children(items: &mut ItemStore, mod_id: ItemId, children: Vec<ItemId>) {
    if let ItemKind::Module(ref mut m) = items.get_mut(mod_id).kind {
        m.children = children;
    }
}

/// Scan derived impl blocks among children and record trait names on their target structs/enums.
fn populate_derived_traits(items: &mut ItemStore, children: &[ItemId]) {
    // Collect (type_name, trait_name) pairs from derived impls.
    // Skip compiler-internal lang-item derived traits (e.g., StructuralPartialEq, TrivialClone)
    // — these aren't real derive macros and can't be emitted as #[derive(...)].
    let derived: Vec<(String, String)> = children.iter().filter_map(|&cid| {
        let item = items.get(cid);
        if let ItemKind::Impl(ref imp) = item.kind {
            if imp.is_derived && !imp.is_lang_item_derived {
                if let Some(ref trait_name) = imp.trait_name {
                    return Some((imp.self_type_name.clone(), trait_name.clone()));
                }
            }
        }
        None
    }).collect();

    // Apply to matching structs/enums
    for (type_name, trait_name) in derived {
        for &cid in children {
            let item = items.get(cid);
            if item.name != type_name { continue; }
            match &item.kind {
                ItemKind::Struct(_) | ItemKind::Enum(_) => {
                    let m = items.get_mut(cid);
                    match &mut m.kind {
                        ItemKind::Struct(s) => {
                            if !s.derived_traits.contains(&trait_name) {
                                s.derived_traits.push(trait_name);
                            }
                        }
                        ItemKind::Enum(e) => {
                            if !e.derived_traits.contains(&trait_name) {
                                e.derived_traits.push(trait_name);
                            }
                        }
                        _ => {}
                    }
                    break;
                }
                _ => {}
            }
        }
    }
}

/// Resolve trackability for all modules recursively (called after strip_module_prefixes).
fn resolve_all_trackability(items: &mut ItemStore, module_id: ItemId) {
    let children: Vec<ItemId> = match &items.get(module_id).kind {
        ItemKind::Module(m) => m.children.clone(),
        _ => return,
    };

    // Recurse into child modules first (bottom-up)
    for &cid in &children {
        if matches!(&items.get(cid).kind, ItemKind::Module(_)) {
            resolve_all_trackability(items, cid);
        }
    }

    // Then resolve this module's types
    resolve_trackability(items, &children);
}

/// Resolve trackability for all structs and enums in a module.
///
/// Uses lazy recursive evaluation with cycle detection:
/// - Structs with private fields are already `Resolved(OwnField)`
/// - Structs with all-public fields check if any field's type is trackable → `Delegated(field_name)` or `None`
/// - Enums check if ALL variants have at least one trackable field → `Delegated(field_name)` or `None`
/// - `Evaluating` state breaks cycles (treated as not-trackable)
fn resolve_trackability(items: &mut ItemStore, children: &[ItemId]) {
    // Build a name → ItemId map for type lookups
    let type_map: std::collections::HashMap<String, ItemId> = children.iter().filter_map(|&cid| {
        let item = items.get(cid);
        match &item.kind {
            ItemKind::Struct(_) | ItemKind::Enum(_) => Some((item.name.clone(), cid)),
            _ => None,
        }
    }).collect();

    // Resolve each type that hasn't been resolved yet
    for &cid in children {
        let is_unresolved = match &items.get(cid).kind {
            ItemKind::Struct(s) => !matches!(s.trackability, EvaluationStatus::Resolved(_)),
            ItemKind::Enum(e) => !matches!(e.trackability, EvaluationStatus::Resolved(_)),
            _ => false,
        };
        if is_unresolved {
            resolve_type_trackability(items, cid, &type_map);
        }
    }
}

/// Recursively resolve trackability for a single type.
/// Returns the resolved Trackability.
fn resolve_type_trackability(
    items: &mut ItemStore,
    id: ItemId,
    type_map: &std::collections::HashMap<String, ItemId>,
) -> Trackability {
    // Check current state
    match &items.get(id).kind {
        ItemKind::Struct(s) => match &s.trackability {
            EvaluationStatus::Resolved(t) => return t.clone(),
            EvaluationStatus::Evaluating => return Trackability::None, // cycle → not trackable
            EvaluationStatus::Unevaluated => {}
        },
        ItemKind::Enum(e) => match &e.trackability {
            EvaluationStatus::Resolved(t) => return t.clone(),
            EvaluationStatus::Evaluating => return Trackability::None,
            EvaluationStatus::Unevaluated => {}
        },
        _ => return Trackability::None,
    }

    // Mark as evaluating (cycle detection)
    match &mut items.get_mut(id).kind {
        ItemKind::Struct(s) => s.trackability = EvaluationStatus::Evaluating,
        ItemKind::Enum(e) => e.trackability = EvaluationStatus::Evaluating,
        _ => return Trackability::None,
    }

    let result = match items.get(id).kind.clone() {
        ItemKind::Struct(s) => resolve_struct_trackability(items, &s, type_map),
        ItemKind::Enum(e) => resolve_enum_trackability(items, &e, type_map),
        _ => Trackability::None,
    };

    // Store the result
    match &mut items.get_mut(id).kind {
        ItemKind::Struct(s) => s.trackability = EvaluationStatus::Resolved(result.clone()),
        ItemKind::Enum(e) => e.trackability = EvaluationStatus::Resolved(result.clone()),
        _ => {}
    }

    result
}

/// Resolve trackability for a struct.
/// Delegation to a trackable PUBLIC field takes priority; OwnField is fallback for private-field structs.
fn resolve_struct_trackability(
    items: &mut ItemStore,
    s: &StructData,
    type_map: &std::collections::HashMap<String, ItemId>,
) -> Trackability {
    // First: check if any PUBLIC field's type is trackable (delegation takes priority).
    // Private fields are wrapped in PhantomData during codegen, so delegation through
    // them would generate `self.field.adt_mock_id()` on a PhantomData wrapper — which fails.
    for &fid in &s.fields {
        let field = items.get(fid);
        if !field.is_pub() { continue; } // skip private fields — they become PhantomData
        let field_name = field.name.clone();
        let ItemKind::Field(ref fd) = field.kind else { continue; };
        let type_name = extract_base_type_name(&fd.ty);
        if let Some(&type_id) = type_map.get(&type_name) {
            let inner = resolve_type_trackability(items, type_id, type_map);
            if inner.is_trackable() {
                return Trackability::Delegated(field_name);
            }
        }
    }

    // Fallback: if the struct has at least one private field, it gets its own _adt_mock_id
    let has_private_field = s.fields.iter().any(|&fid| !items.get(fid).is_pub());
    if has_private_field {
        return Trackability::OwnField;
    }

    Trackability::None
}

/// Resolve trackability for an enum.
/// Trackable if ALL variants have at least one trackable field.
fn resolve_enum_trackability(
    items: &mut ItemStore,
    e: &EnumData,
    type_map: &std::collections::HashMap<String, ItemId>,
) -> Trackability {
    if e.variants.is_empty() { return Trackability::None; }

    // First pass: collect field type names per variant (immutable borrow only)
    let variant_field_types: Vec<Vec<(String, String)>> = e.variants.iter().map(|&vid| {
        let variant = items.get(vid);
        let ItemKind::Variant(ref vd) = variant.kind else { return vec![]; };
        if vd.fields.is_empty() { return vec![]; }

        vd.fields.iter().filter_map(|&fid| {
            let field = items.get(fid);
            let field_name = field.name.clone();
            let ItemKind::Field(ref fd) = field.kind else { return None; };
            let type_name = extract_base_type_name(&fd.ty);
            if type_map.contains_key(&type_name) {
                Some((field_name, type_name))
            } else {
                None
            }
        }).collect()
    }).collect();

    // Second pass: resolve trackability for each variant's fields (mutable borrow)
    let all_trackable = variant_field_types.iter().all(|fields| {
        if fields.is_empty() { return false; }
        fields.iter().any(|(_, type_name)| {
            if let Some(&type_id) = type_map.get(type_name) {
                let inner = resolve_type_trackability(items, type_id, type_map);
                inner.is_trackable()
            } else {
                false
            }
        })
    });

    if all_trackable {
        Trackability::Delegated("_match".to_string())
    } else {
        Trackability::None
    }
}

/// Extract the base type name from a TypeRepr (stripping generics and path segments).
pub fn extract_base_type_name(ty: &crate::type_repr::TypeRepr) -> String {
    match ty {
        crate::type_repr::TypeRepr::Named { path, .. } => {
            let name = path.name();
            // Strip generic args if embedded (e.g., "Tracked<i32>" → "Tracked")
            match name.find('<') {
                Some(idx) => name[..idx].to_string(),
                None => name.to_string(),
            }
        }
        _ => String::new(),
    }
}

/// Collect type definitions for publicly re-exported items from private modules.
///
/// When a crate has `pub use self::error::Error;`, the `Error` type is defined in
/// the private `error` module. The normal collection skips private modules, so this
/// function fills in the gaps by collecting struct/enum/trait definitions for
/// DefIds that appear in the reexport map but weren't already collected.
fn collect_reexported_types<'tcx>(
    tcx: TyCtxt<'tcx>,
    items: &mut ItemStore,
    children: &mut Vec<ItemId>,
    reexport_map: &ReexportMap,
) {
    // Build set of already-collected type names
    let collected_names: std::collections::HashSet<String> = children.iter()
        .map(|&cid| items.get(cid).name.clone())
        .collect();

    for (def_id, public_path) in reexport_map {
        let public_name = public_path.name().to_string();

        // Skip if already collected
        if collected_names.contains(&public_name) { continue; }

        // Only collect local items
        let Some(local_def_id) = def_id.as_local() else { continue; };

        let hir_node = tcx.hir_node_by_def_id(local_def_id);
        match hir_node {
            rustc_hir::Node::Item(item) => {
                match &item.kind {
                    rustc_hir::ItemKind::Struct(_ident, _generics, vd) => {
                        if let Some(id) = collect_struct(tcx, *def_id, &public_name, vd, items, reexport_map) {
                            log::debug!("collect_reexported_types: collected struct '{}' from private module", public_name);
                            children.push(id);
                        }
                    }
                    rustc_hir::ItemKind::Enum(_ident, _generics, ed) => {
                        if let Some(id) = collect_enum(tcx, *def_id, &public_name, ed, items, reexport_map) {
                            log::debug!("collect_reexported_types: collected enum '{}' from private module", public_name);
                            children.push(id);
                        }
                    }
                    rustc_hir::ItemKind::Trait { ident, items: ti, bounds, .. } => {
                        if let Some(id) = collect_trait(tcx, *def_id, &public_name, ti, bounds, items, reexport_map) {
                            log::debug!("collect_reexported_types: collected trait '{}' from private module", public_name);
                            children.push(id);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Item collection
// ═══════════════════════════════════════════════════════════════════════════════

fn collect_function<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId,
    sig: &rustc_hir::FnSig<'tcx>, body_id: rustc_hir::BodyId, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let name = tcx.item_name(def_id).to_string();
    let fn_sig = tcx.fn_sig(def_id).skip_binder().skip_binder();
    let body = tcx.hir_body(body_id);

    let params: Vec<ParamModel> = body.params.iter()
        .zip(fn_sig.inputs().iter())
        .map(|(param, ty)| {
            let pname = match param.pat.kind {
                rustc_hir::PatKind::Binding(_, _, ident, _) => ident.name.to_string(),
                _ => "_".to_string(),
            };
            ParamModel { name: pname, ty: ty_to_type_repr_from_ty(tcx, *ty, reexport_map) }
        })
        .collect();

    let return_type = if fn_sig.output().is_unit() { TypeRepr::unit() } else { ty_to_type_repr_from_ty(tcx, fn_sig.output(), reexport_map) };

    Some(items.alloc(&name, Visibility::Public, ItemKind::Function(FunctionData {
        generics: collect_generics(tcx, def_id, reexport_map),
        qualifiers: collect_fn_qualifiers(&sig.header),
        params,
        return_type,
    })))
}

fn collect_struct<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId, name: &str,
    variant_data: &rustc_hir::VariantData<'tcx>, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let (kind, field_ids) = collect_fields(tcx, variant_data, items, reexport_map);
    let repr = convert_repr(tcx, def_id);
    let vis = if tcx.visibility(def_id).is_public() { Visibility::Public } else { Visibility::Private };

    let sid = items.alloc(name, vis, ItemKind::Struct(StructData {
        generics: collect_generics(tcx, def_id, reexport_map),
        kind,
        fields: field_ids,
        trackability: EvaluationStatus::Unevaluated,
        derived_traits: Vec::new(),
    }));

    if let Some(repr_info) = repr {
        items.get_mut(sid).attrs.push(Attribute::Repr(repr_info));
    }
    Some(sid)
}

fn collect_fields<'tcx>(
    tcx: TyCtxt<'tcx>, variant_data: &rustc_hir::VariantData<'tcx>, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> (StructKind, Vec<ItemId>) {
    match variant_data {
        rustc_hir::VariantData::Struct { fields, .. } => {
            let ids = fields.iter().map(|field| {
                let vis = if tcx.visibility(field.def_id.to_def_id()).is_public() { Visibility::Public } else { Visibility::Private };
                let ty = tcx.type_of(field.def_id).skip_binder();
                items.alloc(field.ident.name.to_string(), vis, ItemKind::Field(FieldData { ty: ty_to_type_repr_from_ty(tcx, ty, reexport_map) }))
            }).collect();
            (StructKind::Plain, ids)
        }
        rustc_hir::VariantData::Tuple(fields, _, _) => {
            let ids = fields.iter().enumerate().map(|(i, field)| {
                let vis = if tcx.visibility(field.def_id.to_def_id()).is_public() { Visibility::Public } else { Visibility::Private };
                let ty = tcx.type_of(field.def_id).skip_binder();
                items.alloc(format!("{}", i), vis, ItemKind::Field(FieldData { ty: ty_to_type_repr_from_ty(tcx, ty, reexport_map) }))
            }).collect();
            (StructKind::Tuple, ids)
        }
        rustc_hir::VariantData::Unit(..) => (StructKind::Unit, Vec::new()),
    }
}

fn collect_enum<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId, name: &str,
    enum_def: &rustc_hir::EnumDef<'tcx>, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let variant_ids: Vec<ItemId> = enum_def.variants.iter().map(|variant| {
        let vname = variant.ident.name.to_string();
        let (kind, field_ids): (StructKind, Vec<ItemId>) = match &variant.data {
            rustc_hir::VariantData::Tuple(fields, _, _) => (StructKind::Tuple, fields.iter().enumerate().map(|(i, f)| {
                let ty = tcx.type_of(f.def_id).skip_binder();
                items.alloc(format!("{}", i), Visibility::Public, ItemKind::Field(FieldData { ty: ty_to_type_repr_from_ty(tcx, ty, reexport_map) }))
            }).collect()),
            rustc_hir::VariantData::Struct { fields, .. } => (StructKind::Plain, fields.iter().map(|f| {
                let ty = tcx.type_of(f.def_id).skip_binder();
                items.alloc(f.ident.name.to_string(), Visibility::Public, ItemKind::Field(FieldData { ty: ty_to_type_repr_from_ty(tcx, ty, reexport_map) }))
            }).collect()),
            rustc_hir::VariantData::Unit(..) => (StructKind::Unit, Vec::new()),
        };
        items.alloc(vname, Visibility::Public, ItemKind::Variant(VariantData { kind, fields: field_ids }))
    }).collect();

    Some(items.alloc(name, if tcx.visibility(def_id).is_public() { Visibility::Public } else { Visibility::Private }, ItemKind::Enum(EnumData {
        generics: collect_generics(tcx, def_id, reexport_map),
        variants: variant_ids,
        derived_traits: Vec::new(),
        trackability: EvaluationStatus::Unevaluated,
    })))
}

fn collect_type_alias<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId, name: &str,
    _generics: &rustc_hir::Generics<'tcx>, hir_ty: &rustc_hir::Ty<'tcx>,
    items: &mut ItemStore, reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let vis = if tcx.visibility(def_id).is_public() { Visibility::Public } else { Visibility::Private };
    let generics = collect_generics(tcx, def_id, reexport_map);
    let target = hir_ty_to_type_repr(tcx, hir_ty, reexport_map);
    Some(items.alloc(name, vis, ItemKind::TypeAlias(TypeAliasData { generics, target })))
}

fn collect_trait<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId, name: &str,
    trait_item_ids: &[rustc_hir::TraitItemId],
    bounds: &[rustc_hir::GenericBound<'tcx>],
    items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;

    let mut method_ids = Vec::new();
    let mut assoc_type_ids = Vec::new();

    for &tid in trait_item_ids {
        let ti = tcx.hir_trait_item(tid);
        match &ti.kind {
            rustc_hir::TraitItemKind::Fn(fn_sig, _) => {
                let mdid = ti.owner_id.def_id.to_def_id();
                let mname = tcx.item_name(mdid).to_string();
                let ty_fn_sig = tcx.fn_sig(mdid).skip_binder().skip_binder();
                let receiver = detect_receiver(tcx, mdid, ty_fn_sig, reexport_map);
                let (params, return_type) = collect_fn_params_and_ret(tcx, mdid, ty_fn_sig, receiver.has_self(), reexport_map);
                method_ids.push(items.alloc(&mname, Visibility::Public, ItemKind::Method(MethodData {
                    generics: collect_generics(tcx, mdid, reexport_map),
                    qualifiers: collect_fn_qualifiers(&fn_sig.header),
                    receiver, params, return_type,
                })));
            }
            rustc_hir::TraitItemKind::Type(type_bounds, default_ty) => {
                let tname = ti.ident.name.to_string();
                let atid = ti.owner_id.def_id.to_def_id();
                let at_generics = collect_generics(tcx, atid, reexport_map);
                let bounds: Vec<Bound> = type_bounds.iter().filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map)).collect();
                let default = default_ty.map(|_| ty_to_type_repr_from_ty(tcx, tcx.type_of(atid).skip_binder(), reexport_map));
                assoc_type_ids.push(items.alloc(&tname, Visibility::Public, ItemKind::AssociatedType(AssociatedTypeData { generics: at_generics, bounds, ty: default })));
            }
            _ => {}
        }
    }

    let vis = if tcx.visibility(def_id).is_public() { Visibility::Public } else { Visibility::Private };

    Some(items.alloc(name, vis, ItemKind::Trait(TraitData {
        generics: collect_generics(tcx, def_id, reexport_map),
        supertraits: collect_supertraits(tcx, bounds, reexport_map),
        methods: method_ids,
        associated_types: assoc_type_ids,
    })))
}

fn collect_impl_item<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId,
    impl_data: &rustc_hir::Impl<'tcx>, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;

    let self_ty = tcx.type_of(def_id).skip_binder();
    let self_ty_str = format!("{}", self_ty);
    let self_type_name = extract_type_name_from_ty(&self_ty_str);
    if self_type_name.is_empty() { return None; }

    let (trait_name, trait_ref_type) = if impl_data.of_trait.is_some() {
        let trait_ref = tcx.impl_trait_ref(def_id);
        let inner = trait_ref.skip_binder();
        let trait_def_id = inner.def_id;
        let name = tcx.item_name(trait_def_id).to_string();
        let args: Vec<GenericArg> = inner.args.iter().skip(1)
            .filter_map(|arg| {
                match arg.kind() {
                    rustc_middle::ty::GenericArgKind::Type(ty) =>
                        Some(GenericArg::Type(ty_to_type_repr_from_ty(tcx, ty, reexport_map))),
                    rustc_middle::ty::GenericArgKind::Lifetime(region) => {
                        let name = format!("{}", region);
                        if name == "'_" || name.is_empty() { return None; }
                        Some(GenericArg::Lifetime(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))))
                    }
                    rustc_middle::ty::GenericArgKind::Const(ct) => {
                        Some(GenericArg::Const(format!("{}", ct)))
                    }
                }
            })
            .collect();
        let trait_path = if let Some(public_path) = reexport_map.get(&trait_def_id) {
            public_path.clone()
        } else if trait_def_id.is_local() {
            TypePath::from_str(&format!("crate::{}", tcx.def_path_str(trait_def_id)))
        } else {
            TypePath::from_str(&tcx.def_path_str(trait_def_id))
        };
        let tr = TypeRepr::Named { path: trait_path, args };
        (Some(name), Some(tr))
    } else {
        (None, None)
    };

    let is_trait_impl = trait_name.is_some();
    let mut method_ids = Vec::new();
    let mut assoc_type_ids = Vec::new();

    for &ii_id in impl_data.items {
        let ii = tcx.hir_impl_item(ii_id);
        match &ii.kind {
            rustc_hir::ImplItemKind::Fn(..) => {
                let mdid = ii.owner_id.def_id.to_def_id();
                if let Some(mid) = collect_method_from_impl(tcx, mdid, is_trait_impl, items, reexport_map) {
                    method_ids.push(mid);
                }
            }
            rustc_hir::ImplItemKind::Type(ty) => {
                let tname = ii.ident.name.to_string();
                let atid = ii.owner_id.def_id.to_def_id();
                let at_generics = collect_generics(tcx, atid, reexport_map);
                let resolved_ty = tcx.type_of(atid).skip_binder();
                assoc_type_ids.push(items.alloc(&tname, Visibility::Public,
                    ItemKind::AssociatedType(AssociatedTypeData { generics: at_generics, bounds: Vec::new(), ty: Some(ty_to_type_repr_from_ty(tcx, resolved_ty, reexport_map)) })));
            }
            _ => {}
        }
    }

    let is_derived = tcx.is_automatically_derived(def_id);

    // Check if this is a compiler-internal marker derived trait (StructuralPartialEq, TrivialClone).
    // These are NOT real derive macros and must not appear in #[derive(...)].
    // Note: many standard traits (Clone, Copy, PartialEq, PartialOrd) are also lang items,
    // so we can't filter on `as_lang_item().is_some()` — we must check specific names.
    let is_lang_item_derived = is_derived && trait_name.as_ref().map_or(false, |name| {
        matches!(name.as_str(), "StructuralPartialEq" | "TrivialClone")
    });

    Some(items.alloc(
        format!("impl_{}", self_type_name), Visibility::Public,
        ItemKind::Impl(ImplData {
            self_type: ty_to_type_repr_from_ty(tcx, self_ty, reexport_map), self_type_name, self_type_id: None, trait_ref: trait_ref_type, trait_name,
            generics: collect_generics(tcx, def_id, reexport_map), methods: method_ids, associated_types: assoc_type_ids,
            is_derived,
            is_lang_item_derived,
            is_private_trait: false,
        }),
    ))
}

fn collect_method_from_impl<'tcx>(
    tcx: TyCtxt<'tcx>, method_def_id: rustc_hir::def_id::DefId,
    is_trait_impl: bool, items: &mut ItemStore,
    reexport_map: &ReexportMap,
) -> Option<ItemId> {
    let name = tcx.item_name(method_def_id).to_string();
    let fn_sig = tcx.fn_sig(method_def_id).skip_binder().skip_binder();
    let receiver = detect_receiver(tcx, method_def_id, fn_sig, reexport_map);
    let (params, return_type) = collect_fn_params_and_ret(tcx, method_def_id, fn_sig, receiver.has_self(), reexport_map);

    // Extract qualifiers from HIR
    let qualifiers = method_def_id.as_local()
        .and_then(|local_id| {
            match tcx.hir_node_by_def_id(local_id) {
                rustc_hir::Node::ImplItem(ii) => {
                    if let rustc_hir::ImplItemKind::Fn(ref hir_sig, _) = ii.kind {
                        Some(collect_fn_qualifiers(&hir_sig.header))
                    } else { None }
                }
                _ => None,
            }
        })
        .unwrap_or_default();

    let vis = if is_trait_impl || tcx.visibility(method_def_id).is_public() { Visibility::Public } else { Visibility::Private };

    Some(items.alloc(&name, vis, ItemKind::Method(MethodData {
        generics: collect_generics(tcx, method_def_id, reexport_map),
        qualifiers,
        receiver, params, return_type,
    })))
}

/// Shared helper to collect function/method params and return type.
fn collect_fn_params_and_ret<'tcx>(
    tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId,
    fn_sig: rustc_middle::ty::FnSig<'tcx>, has_self: bool,
    reexport_map: &ReexportMap,
) -> (Vec<ParamModel>, TypeRepr) {
    let arg_idents = tcx.fn_arg_idents(def_id);
    let skip = if has_self { 1 } else { 0 };
    let params = arg_idents.iter().skip(skip)
        .zip(fn_sig.inputs().iter().skip(skip))
        .map(|(ident_opt, ty)| ParamModel {
            name: ident_opt.map(|i| i.name.to_string()).unwrap_or_else(|| "_".to_string()),
            ty: ty_to_type_repr_from_ty(tcx, *ty, reexport_map),
        })
        .collect();
    let ret = if fn_sig.output().is_unit() { TypeRepr::unit() } else { ty_to_type_repr_from_ty(tcx, fn_sig.output(), reexport_map) };
    (params, ret)
}

/// Extract function qualifiers (async, unsafe, const, ABI) from a HIR function header.
fn collect_fn_qualifiers(header: &rustc_hir::FnHeader) -> FnQualifiers {
    let abi_name = header.abi.name();
    let abi = if abi_name == "Rust" { None } else { Some(abi_name.to_string()) };
    FnQualifiers {
        is_async: header.is_async(),
        is_unsafe: header.is_unsafe(),
        is_const: matches!(header.constness, rustc_hir::Constness::Const { .. }),
        abi,
    }
}

fn detect_receiver<'tcx>(
    tcx: TyCtxt<'tcx>, method_def_id: rustc_hir::def_id::DefId,
    fn_sig: rustc_middle::ty::FnSig<'tcx>,
    reexport_map: &ReexportMap,
) -> Receiver {
    let Some(local_id) = method_def_id.as_local() else { return Receiver::None; };

    // Get the HIR FnDecl to access ImplicitSelfKind and input types
    let hir_decl: Option<&rustc_hir::FnDecl<'tcx>> = match tcx.hir_node_by_def_id(local_id) {
        rustc_hir::Node::ImplItem(ii) => {
            if let rustc_hir::ImplItemKind::Fn(ref sig, _) = ii.kind { Some(sig.decl) } else { None }
        }
        rustc_hir::Node::TraitItem(ti) => {
            if let rustc_hir::TraitItemKind::Fn(ref sig, _) = ti.kind { Some(sig.decl) } else { None }
        }
        rustc_hir::Node::Item(item) => {
            if let rustc_hir::ItemKind::Fn { sig, .. } = &item.kind { Some(sig.decl) } else { None }
        }
        _ => None,
    };
    let Some(decl) = hir_decl else { return Receiver::None; };

    match decl.implicit_self() {
        rustc_hir::ImplicitSelfKind::Imm | rustc_hir::ImplicitSelfKind::Mut => Receiver::Owned,
        rustc_hir::ImplicitSelfKind::RefImm => {
            // Check for explicit lifetime: &'a self
            extract_ref_lifetime(tcx, decl)
                .map(Receiver::RefLifetime)
                .unwrap_or(Receiver::Ref)
        }
        rustc_hir::ImplicitSelfKind::RefMut => {
            // Check for explicit lifetime: &'a mut self
            extract_ref_lifetime(tcx, decl)
                .map(Receiver::RefMutLifetime)
                .unwrap_or(Receiver::RefMut)
        }
        rustc_hir::ImplicitSelfKind::None => {
            // Could be a static method, or an arbitrary self type (self: Pin<&mut Self>)
            let arg_idents = tcx.fn_arg_idents(method_def_id);
            let has_self = arg_idents.first().is_some_and(|i| i.is_some_and(|i| i.name.as_str() == "self"));
            if has_self {
                // Arbitrary self type — get from fn_sig
                if let Some(&first_ty) = fn_sig.inputs().first() {
                    Receiver::Arbitrary(ty_to_type_repr_from_ty(tcx, first_ty, reexport_map))
                } else {
                    Receiver::Owned
                }
            } else {
                Receiver::None
            }
        }
    }
}

/// Extract an explicit lifetime from the first parameter's HIR type (for &'a self / &'a mut self).
/// Returns None for elided lifetimes.
fn extract_ref_lifetime<'tcx>(tcx: TyCtxt<'tcx>, decl: &rustc_hir::FnDecl<'tcx>) -> Option<String> {
    let first_ty = decl.inputs.first()?;
    if let rustc_hir::TyKind::Ref(lifetime, _, _) = &first_ty.kind {
        let name = lifetime.ident.name.to_string();
        // Elided lifetimes show up as "'_" — don't emit those
        if name == "'_" || name == "''" { return None; }
        let name = if name.starts_with('\'') { name } else { format!("'{name}") };
        Some(name)
    } else {
        None
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Impl collection with filtering
// ═══════════════════════════════════════════════════════════════════════════════

fn known_types_and_traits(items: &ItemStore, children: &[ItemId]) -> (std::collections::HashMap<String, ItemId>, std::collections::HashSet<String>) {
    let mut types = std::collections::HashMap::new();
    let mut traits = std::collections::HashSet::new();
    for &id in children {
        let item = items.get(id);
        match &item.kind {
            ItemKind::Struct(_) | ItemKind::Enum(_) => { types.insert(item.name.clone(), id); }
            ItemKind::Trait(_) => { traits.insert(item.name.clone()); }
            _ => {}
        }
    }
    (types, traits)
}

/// Where to iterate for impl blocks.
enum IterSource<'a, 'tcx> {
    Root,
    Submodule(&'a rustc_hir::Mod<'tcx>),
}

fn collect_impls_from_iter<'a, 'tcx>(
    tcx: TyCtxt<'tcx>, items: &mut ItemStore,
    known_types: &std::collections::HashMap<String, ItemId>,
    known_traits: &std::collections::HashSet<String>,
    children: &mut Vec<ItemId>,
    source: IterSource<'a, 'tcx>,
    reexport_map: &ReexportMap,
) {
    // Collect def_ids of impl items first, then process them
    let impl_def_ids: Vec<(rustc_hir::def_id::DefId, &rustc_hir::Impl<'tcx>)> = match source {
        IterSource::Root => {
            tcx.hir_crate_items(()).free_items().filter_map(|item_id| {
                let item = tcx.hir_node(item_id.hir_id());
                let rustc_hir::Node::Item(item) = item else { return None };
                let local = item.owner_id.def_id;
                if tcx.local_parent(local) != rustc_hir::def_id::CRATE_DEF_ID { return None; }
                if let rustc_hir::ItemKind::Impl(impl_data) = &item.kind {
                    Some((local.to_def_id(), impl_data as &rustc_hir::Impl<'tcx>))
                } else { None }
            }).collect()
        }
        IterSource::Submodule(mod_data) => {
            mod_data.item_ids.iter().filter_map(|&item_id| {
                let item = tcx.hir_node(item_id.hir_id());
                let rustc_hir::Node::Item(item) = item else { return None };
                if let rustc_hir::ItemKind::Impl(impl_data) = &item.kind {
                    Some((item.owner_id.def_id.to_def_id(), impl_data as &rustc_hir::Impl<'tcx>))
                } else { None }
            }).collect()
        }
    };

    for (def_id, impl_data) in impl_def_ids {
        if let Some(impl_id) = collect_impl_item(tcx, def_id, impl_data, items, reexport_map) {
            let item = items.get(impl_id);
            let ItemKind::Impl(ref imp) = item.kind else { continue };
            let stn = imp.self_type_name.clone();
            let tn = imp.trait_name.clone();

            let type_id = known_types.get(&stn).copied();
            if type_id.is_none() {
                log::debug!("AnalysisPass: skipping impl for unknown type '{}'", stn);
                continue;
            }
            // Store the resolved type ItemId on the impl
            if let ItemKind::Impl(ref mut imp) = items.get_mut(impl_id).kind {
                imp.self_type_id = type_id;
            }
            match &tn {
                None => children.push(impl_id),
                Some(t) if known_traits.contains(t) => {
                    // Check if this is a private local trait
                    if impl_data.of_trait.is_some() {
                        let trait_ref = tcx.impl_trait_ref(def_id);
                        let trait_def_id = trait_ref.skip_binder().def_id;
                        if trait_def_id.is_local() && !tcx.visibility(trait_def_id).is_public() {
                            let m = items.get_mut(impl_id);
                            if let ItemKind::Impl(ref mut imp) = m.kind {
                                imp.is_private_trait = true;
                            }
                        }
                    }
                    children.push(impl_id);
                }
                Some(_) => {
                    // External trait (not locally defined, e.g., Debug, Default, Clone).
                    // or private local trait not in known_traits (shouldn't happen now).
                    if impl_data.of_trait.is_some() {
                        let trait_ref = tcx.impl_trait_ref(def_id);
                        let trait_def_id = trait_ref.skip_binder().def_id;
                        if trait_def_id.is_local() && !tcx.visibility(trait_def_id).is_public() {
                            let m = items.get_mut(impl_id);
                            if let ItemKind::Impl(ref mut imp) = m.kind {
                                imp.is_private_trait = true;
                            }
                        }
                    }
                    children.push(impl_id);
                }
            }
        }
    }
}

// (enrich_trait_impls removed — TraitImplInfo no longer used)

// ═══════════════════════════════════════════════════════════════════════════════
// Type helpers
// ═══════════════════════════════════════════════════════════════════════════════

fn convert_repr<'tcx>(tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId) -> Option<ReprInfo> {
    let adt = tcx.adt_def(def_id);
    let repr = adt.repr();
    let layout = if repr.c() { PrimaryLayout::C }
        else if repr.transparent() { PrimaryLayout::Transparent }
        else if let Some(int_ty) = repr.int { PrimaryLayout::Int(format!("{:?}", int_ty).to_lowercase()) }
        else { PrimaryLayout::Rust };
    let alignment = if repr.packed() { Some(AlignmentModifier::Packed(repr.pack.map(|a| a.bytes() as u32).unwrap_or(1))) }
        else if let Some(align) = repr.align { Some(AlignmentModifier::Align(align.bytes() as u32)) }
        else { None };
    let info = ReprInfo { layout, alignment };
    if info.is_default() { None } else { Some(info) }
}

fn extract_type_name_from_ty(ty_str: &str) -> String {
    let base = if let Some(idx) = ty_str.find('<') { &ty_str[..idx] } else { ty_str };
    if let Some(idx) = base.rfind("::") { base[idx + 2..].to_string() } else { base.to_string() }
}

/// Assign generated HRTB lifetime names to bare references and anonymous lifetime
/// args in a TypeRepr tree. Walks depth-first and assigns the next available
/// lifetime from `names` to each `Reference { lifetime: None }` and each
/// `GenericArg::Lifetime("_")` encountered. This matches rustc's desugaring
/// where `Fn(&A, &B)` becomes `for<'a, 'b> Fn(&'a A, &'b B)` and
/// `Fn(ReqRep<'_>)` becomes `for<'a> Fn(ReqRep<'a>)`.
fn assign_hrtb_lifetimes(ty: &mut TypeRepr, names: &[String], idx: &mut usize) {
    match ty {
        TypeRepr::Reference { lifetime, inner, .. } => {
            if lifetime.is_none() && *idx < names.len() {
                *lifetime = Some(crate::type_repr::Lifetime::new(names[*idx].trim_start_matches('\'')));
                *idx += 1;
            }
            assign_hrtb_lifetimes(inner, names, idx);
        }
        TypeRepr::Named { args, .. } => {
            for arg in args.iter_mut() {
                match arg {
                    GenericArg::Type(inner) => {
                        assign_hrtb_lifetimes(inner, names, idx);
                    }
                    GenericArg::Lifetime(lt) if lt.to_source() == "'_" && *idx < names.len() => {
                        *lt = crate::type_repr::Lifetime::new(names[*idx].trim_start_matches('\''));
                        *idx += 1;
                    }
                    _ => {}
                }
            }
        }
        TypeRepr::Tuple(elements) => {
            for e in elements.iter_mut() { assign_hrtb_lifetimes(e, names, idx); }
        }
        TypeRepr::Slice(inner) => assign_hrtb_lifetimes(inner, names, idx),
        TypeRepr::Array { element, .. } => assign_hrtb_lifetimes(element, names, idx),
        TypeRepr::RawPointer { inner, .. } => assign_hrtb_lifetimes(inner, names, idx),
        TypeRepr::FnPointer { params, return_type, .. } => {
            for p in params.iter_mut() { assign_hrtb_lifetimes(p, names, idx); }
            assign_hrtb_lifetimes(return_type, names, idx);
        }
        TypeRepr::FnTrait { params, return_type, .. } => {
            for p in params.iter_mut() { assign_hrtb_lifetimes(p, names, idx); }
            assign_hrtb_lifetimes(return_type, names, idx);
        }
        TypeRepr::Projection { self_ty, trait_args, .. } => {
            assign_hrtb_lifetimes(self_ty, names, idx);
            for arg in trait_args.iter_mut() {
                if let GenericArg::Type(inner) = arg {
                    assign_hrtb_lifetimes(inner, names, idx);
                }
            }
        }
        _ => {}
    }
}

/// Convert a HIR generic bound to a `Bound`.
fn hir_bound_to_bound<'tcx>(tcx: TyCtxt<'tcx>, b: &rustc_hir::GenericBound<'tcx>, reexport_map: &ReexportMap) -> Option<Bound> {
    match b {
        rustc_hir::GenericBound::Trait(poly) => {
            let segments = &poly.trait_ref.path.segments;
            // Try to resolve the trait via its DefId and the reexport map
            let (path_vec, args) = if let rustc_hir::def::Res::Def(_, def_id) = poly.trait_ref.path.res {
                let resolved_path = if let Some(public_path) = reexport_map.get(&def_id) {
                    public_path.segments.clone()
                } else if def_id.is_local() {
                    // Prepend crate:: so the path resolves from any module depth
                    TypePath::from_str(&format!("crate::{}", tcx.def_path_str(def_id))).segments
                } else {
                    TypePath::from_str(&tcx.def_path_str(def_id)).segments
                };
                let args = segments.last().map(|s| extract_generic_args_from_segment(tcx, s, reexport_map)).unwrap_or_default();
                (resolved_path, args)
            } else {
                let path: Vec<String> = segments.iter().map(|s| s.ident.name.to_string()).collect();
                let args = segments.last().map(|s| extract_generic_args_from_segment(tcx, s, reexport_map)).unwrap_or_default();
                (path, args)
            };
            if path_vec.is_empty() { return None; }
            let mut trait_path = TypeRepr::with_args(path_vec.clone(), args.clone());

            // Detect Fn-family traits and convert to TypeRepr::FnTrait for stable
            // parenthetical syntax Fn(A) -> B instead of internal Fn<(A,), Output=B>
            let fn_kind = match path_vec.last().map(|s| s.as_str()) {
                Some("Fn") => Some(crate::type_repr::FnTraitKind::Fn),
                Some("FnMut") => Some(crate::type_repr::FnTraitKind::FnMut),
                Some("FnOnce") => Some(crate::type_repr::FnTraitKind::FnOnce),
                _ => None,
            };
            if let Some(kind) = fn_kind {
                let mut params = Vec::new();
                let mut return_type = TypeRepr::Tuple(vec![]); // default: ()
                for arg in &args {
                    match arg {
                        GenericArg::Type(TypeRepr::Tuple(elements)) => {
                            params = elements.clone();
                        }
                        GenericArg::Binding(name, ty) if name == "Output" => {
                            return_type = ty.clone();
                        }
                        _ => {}
                    }
                }
                trait_path = TypeRepr::FnTrait {
                    kind,
                    params,
                    return_type: Box::new(return_type),
                };
            }

            // Count anonymous HRTB lifetimes that were dropped
            let anon_hrtb_count = poly.bound_generic_params.iter().filter(|p| {
                if let rustc_hir::GenericParamKind::Lifetime { .. } = &p.kind {
                    let raw = p.name.ident().name.to_string();
                    raw == "'_" || raw.is_empty()
                } else {
                    false
                }
            }).count();

            let mut for_lifetime_names: Vec<String> = poly.bound_generic_params.iter().filter_map(|p| {
                if let rustc_hir::GenericParamKind::Lifetime { .. } = &p.kind {
                    let raw = p.name.ident().name.to_string();
                    if raw == "'_" || raw.is_empty() { return None; }
                    Some(if raw.starts_with('\'') { raw } else { format!("'{}", raw) })
                } else {
                    None
                }
            }).collect();

            // For each anonymous HRTB lifetime, generate a fresh name and assign it
            // to bare references in the trait path args (depth-first order).
            if anon_hrtb_count > 0 {
                let mut generated: Vec<String> = Vec::new();
                for i in 0..anon_hrtb_count {
                    generated.push(format!("'__hrtb_{}", i));
                }
                // Assign generated lifetimes to bare references in the trait path
                let mut lt_idx = 0;
                assign_hrtb_lifetimes(&mut trait_path, &generated, &mut lt_idx);
                for_lifetime_names.extend(generated);
            }

            let for_lifetimes = ForLifetimes(for_lifetime_names);

            let is_maybe = matches!(poly.modifiers, rustc_hir::TraitBoundModifiers { polarity: rustc_hir::BoundPolarity::Maybe(_), .. });

            Some(Bound::Trait(TraitBound { path: trait_path, for_lifetimes, is_maybe }))
        }
        rustc_hir::GenericBound::Outlives(lt) => {
            let raw = lt.ident.name.to_string();
            let name = if raw.starts_with('\'') { raw } else { format!("'{}", raw) };
            Some(Bound::Lifetime(name))
        }
        _ => None,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Generics collection — builds GenericParams with declaration-order Vec<GenericParam>
// ═══════════════════════════════════════════════════════════════════════════════

fn collect_generics<'tcx>(tcx: TyCtxt<'tcx>, def_id: rustc_hir::def_id::DefId, reexport_map: &ReexportMap) -> GenericParams {
    let Some(local_id) = def_id.as_local() else { return GenericParams::empty(); };
    let hir_generics = match tcx.hir_node_by_def_id(local_id) {
        rustc_hir::Node::Item(item) => match &item.kind {
            rustc_hir::ItemKind::Fn { generics, .. } => Some(*generics),
            rustc_hir::ItemKind::Struct(_, generics, _) => Some(*generics),
            rustc_hir::ItemKind::Enum(_, generics, _) => Some(*generics),
            rustc_hir::ItemKind::Trait { generics, .. } => Some(*generics),
            rustc_hir::ItemKind::Impl(d) => Some(d.generics),
            rustc_hir::ItemKind::TyAlias(_, generics, _) => Some(*generics),
            _ => None,
        },
        rustc_hir::Node::TraitItem(item) => Some(item.generics),
        rustc_hir::Node::ImplItem(item) => Some(item.generics),
        _ => None,
    };
    let Some(hir_gen) = hir_generics else { return GenericParams::empty(); };

    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;

    // Build params in declaration order (single Vec<GenericParam>)
    let mut params = Vec::new();

    for param in hir_gen.params {
        match &param.kind {
            rustc_hir::GenericParamKind::Lifetime { .. } => {
                let raw = param.name.ident().name.to_string();
                let name = if raw.starts_with('\'') { raw } else { format!("'{}", raw) };
                let lifetime_bounds: Vec<String> = hir_gen.bounds_for_param(param.def_id).flat_map(|bp| {
                    bp.bounds.iter().filter_map(|b| match b {
                        rustc_hir::GenericBound::Outlives(lt) => {
                            let raw = lt.ident.name.to_string();
                            Some(if raw.starts_with('\'') { raw } else { format!("'{}", raw) })
                        }
                        _ => None,
                    })
                }).collect();
                params.push(GenericParam::Lifetime(LifetimeParam { name, bounds: lifetime_bounds }));
            }
            rustc_hir::GenericParamKind::Type { default, .. } => {
                let bounds: Vec<Bound> = hir_gen.bounds_for_param(param.def_id).flat_map(|bp| {
                    bp.bounds.iter().filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map))
                }).collect();
                let default_type = default.map(|_| ty_to_type_repr_from_ty(tcx, tcx.type_of(param.def_id).skip_binder(), reexport_map));
                params.push(GenericParam::Type(TypeParam { name: sanitize_type_param_name(&param.name.ident().name.to_string()), bounds, default: default_type }));
            }
            rustc_hir::GenericParamKind::Const { ty, default, .. } => {
                let default_val = default.map(|d| {
                    match d.kind {
                        rustc_hir::ConstArgKind::Anon(anon) => {
                            let body = tcx.hir_body(anon.body);
                            rustc_hir_pretty::expr_to_string(ann, body.value)
                        }
                        rustc_hir::ConstArgKind::Path(ref qpath) => {
                            rustc_hir_pretty::qpath_to_string(ann, qpath)
                        }
                        _ => format!("{:?}", d.kind),
                    }
                });
                params.push(GenericParam::Const(ConstParam {
                    name: param.name.ident().name.to_string(),
                    ty: ty_to_type_repr_from_ty(tcx, tcx.type_of(param.def_id).skip_binder(), reexport_map),
                    default: default_val,
                }));
            }
        }
    }

    // Where clauses
    let mut where_clauses = Vec::new();
    for pred in hir_gen.predicates {
        match pred.kind {
            rustc_hir::WherePredicateKind::BoundPredicate(bp) => {
                let bounds: Vec<Bound> = bp.bounds.iter().filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map)).collect();
                if !bounds.is_empty() {
                    let for_lifetimes = ForLifetimes(
                        bp.bound_generic_params.iter().filter_map(|p| {
                            if let rustc_hir::GenericParamKind::Lifetime { .. } = &p.kind {
                                let raw = p.name.ident().name.to_string();
                                // Skip anonymous lifetimes — `for<'_>` is invalid syntax.
                                if raw == "'_" || raw.is_empty() { return None; }
                                Some(if raw.starts_with('\'') { raw } else { format!("'{}", raw) })
                            } else {
                                None
                            }
                        }).collect()
                    );
                    where_clauses.push(WherePredicate::TypeBound { for_lifetimes, ty: hir_ty_to_type_repr(tcx, bp.bounded_ty, reexport_map), bounds });
                }
            }
            rustc_hir::WherePredicateKind::RegionPredicate(rp) => {
                let lbs: Vec<String> = rp.bounds.iter().filter_map(|b| match b {
                    rustc_hir::GenericBound::Outlives(lt) => {
                        let raw = lt.ident.name.to_string();
                        Some(if raw.starts_with('\'') { raw } else { format!("'{}", raw) })
                    }
                    _ => None,
                }).collect();
                if !lbs.is_empty() {
                    let raw = rp.lifetime.ident.name.to_string();
                    let lifetime = if raw.starts_with('\'') { raw } else { format!("'{}", raw) };
                    where_clauses.push(WherePredicate::LifetimeBound { lifetime, bounds: lbs });
                }
            }
            _ => {}
        }
    }

    GenericParams { params, where_clauses }
}

fn extract_generic_args_from_segment<'tcx>(tcx: TyCtxt<'tcx>, segment: &rustc_hir::PathSegment<'tcx>, reexport_map: &ReexportMap) -> Vec<crate::type_repr::GenericArg> {
    use crate::type_repr::GenericArg as GA;
    let Some(args) = segment.args else { return vec![]; };
    let hir_ctx: &dyn rustc_hir::intravisit::HirTyCtxt<'_> = &tcx;
    let ann: &dyn rustc_hir_pretty::PpAnn = &hir_ctx;
    let mut result = Vec::new();
    for arg in args.args {
        match arg {
            rustc_hir::GenericArg::Type(ty) => {
                result.push(GA::Type(hir_ty_to_type_repr(tcx, ty.as_unambig_ty(), reexport_map)));
            }
            rustc_hir::GenericArg::Lifetime(lt) => {
                let name = lt.ident.name.to_string();
                if name != "'_" {
                    result.push(GA::Lifetime(crate::type_repr::Lifetime::new(name.trim_start_matches('\''))));
                } else {
                    result.push(GA::Lifetime(crate::type_repr::Lifetime::new("_")));
                }
            }
            rustc_hir::GenericArg::Const(ct) => {
                let const_str = match ct.as_unambig_ct().kind {
                    rustc_hir::ConstArgKind::Anon(anon) => {
                        let body = tcx.hir_body(anon.body);
                        rustc_hir_pretty::expr_to_string(ann, body.value)
                    }
                    rustc_hir::ConstArgKind::Path(ref qpath) => {
                        rustc_hir_pretty::qpath_to_string(ann, qpath)
                    }
                    _ => format!("{:?}", ct.as_unambig_ct().kind),
                };
                result.push(GA::Const(const_str));
            }
            _ => {}
        }
    }
    for c in args.constraints {
        match &c.kind {
            rustc_hir::AssocItemConstraintKind::Equality { term } => {
                if let rustc_hir::Term::Ty(ty) = term {
                    result.push(GA::Binding(c.ident.name.to_string(), hir_ty_to_type_repr(tcx, ty, reexport_map)));
                }
            }
            rustc_hir::AssocItemConstraintKind::Bound { bounds } => {
                let bound_strs: Vec<String> = bounds.iter()
                    .filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map))
                    .map(|b| b.to_source())
                    .collect();
                if !bound_strs.is_empty() {
                    result.push(GA::BoundConstraint(c.ident.name.to_string(), bound_strs.join(" + ")));
                }
            }
        }
    }
    result
}

fn collect_supertraits<'tcx>(tcx: TyCtxt<'tcx>, bounds: &[rustc_hir::GenericBound<'tcx>], reexport_map: &ReexportMap) -> Vec<Bound> {
    bounds.iter().filter_map(|b| hir_bound_to_bound(tcx, b, reexport_map)).collect()
}

// ═══════════════════════════════════════════════════════════════════════════════
// Post-processing: strip module path prefixes
// ═══════════════════════════════════════════════════════════════════════════════

fn strip_module_prefixes(items: &mut ItemStore, module_id: ItemId, current_path: &[&str]) {
    let prefix = if current_path.is_empty() { String::new() } else { format!("{}::", current_path.join("::")) };

    let children: Vec<ItemId> = match &items.get(module_id).kind {
        ItemKind::Module(m) => m.children.clone(),
        _ => return,
    };

    if !prefix.is_empty() {
        for &cid in &children { strip_item_prefixes(items, cid, &prefix); }
    }

    // Recurse into child modules
    for &cid in &children {
        let name = items.get(cid).name.clone();
        if let ItemKind::Module(_) = &items.get(cid).kind {
            let mut path: Vec<&str> = current_path.to_vec();
            path.push(&name);
            strip_module_prefixes(items, cid, &path);
        }
    }
}

fn strip_item_prefixes(items: &mut ItemStore, id: ItemId, prefix: &str) {
    match items.get(id).kind.clone() {
        ItemKind::Function(mut f) => {
            strip_prefix(&mut f.return_type, prefix);
            for p in &mut f.params { strip_prefix(&mut p.ty, prefix); }
            items.get_mut(id).kind = ItemKind::Function(f);
        }
        ItemKind::Struct(s) => {
            for &fid in &s.fields { strip_field_prefix(items, fid, prefix); }
        }
        ItemKind::Enum(e) => {
            for &vid in &e.variants {
                if let ItemKind::Variant(ref v) = items.get(vid).kind {
                    let fids = v.fields.clone();
                    for fid in fids { strip_field_prefix(items, fid, prefix); }
                }
            }
        }
        ItemKind::Trait(t) => {
            for &mid in &t.methods { strip_method_prefixes(items, mid, prefix); }
        }
        ItemKind::Impl(mut imp) => {
            strip_prefix(&mut imp.self_type, prefix);
            if let Some(ref mut trait_ref) = imp.trait_ref {
                strip_prefix(trait_ref, prefix);
            }
            let mids = imp.methods.clone();
            items.get_mut(id).kind = ItemKind::Impl(imp);
            for mid in mids { strip_method_prefixes(items, mid, prefix); }
        }
        ItemKind::TypeAlias(mut ta) => {
            strip_prefix(&mut ta.target, prefix);
            items.get_mut(id).kind = ItemKind::TypeAlias(ta);
        }
        _ => {}
    }
}

fn strip_field_prefix(items: &mut ItemStore, fid: ItemId, prefix: &str) {
    if let ItemKind::Field(ref mut f) = items.get_mut(fid).kind {
        strip_prefix(&mut f.ty, prefix);
    }
}

fn strip_method_prefixes(items: &mut ItemStore, mid: ItemId, prefix: &str) {
    if let ItemKind::Method(ref m) = items.get(mid).kind {
        let mut m = m.clone();
        strip_prefix(&mut m.return_type, prefix);
        for p in &mut m.params { strip_prefix(&mut p.ty, prefix); }
        items.get_mut(mid).kind = ItemKind::Method(m);
    }
}

fn strip_prefix(ty: &mut TypeRepr, prefix: &str) {
    match ty {
        TypeRepr::Named { path, args } => {
            if path.segments.first().map(|s| s.as_str()) == Some("crate") {
                // For crate:: paths, check if the rest starts with the current module prefix.
                // If so, strip both "crate::" and the module prefix to get a local name.
                // e.g., crate::async_impl::client::Pending in module async_impl::client → Pending
                let prefix_name = prefix.trim_end_matches("::");
                if !prefix_name.is_empty() {
                    let crate_plus_prefix = format!("crate::{}", prefix_name);
                    let crate_prefix_segments: Vec<&str> = crate_plus_prefix.split("::").collect();
                    let matches = crate_prefix_segments.iter().zip(path.segments.iter())
                        .all(|(p, s)| p == &s.as_str());
                    if matches && path.segments.len() > crate_prefix_segments.len() {
                        path.segments = path.segments[crate_prefix_segments.len()..].to_vec();
                        // Recurse into generic args after stripping
                        for arg in args.iter_mut() {
                            if let GenericArg::Type(inner) = arg {
                                strip_prefix(inner, prefix);
                            }
                        }
                        return;
                    }
                }
                // crate:: path that doesn't match current module — leave it absolute
                // Still recurse into args
                for arg in args.iter_mut() {
                    if let GenericArg::Type(inner) = arg {
                        strip_prefix(inner, prefix);
                    }
                }
                return;
            }
            let prefix_name = prefix.trim_end_matches("::");
            // Single-segment path with prefix embedded (legacy flattened)
            if path.segments.len() == 1 && path.segments[0].starts_with(prefix) {
                path.segments[0] = path.segments[0][prefix.len()..].to_string();
            }
            // Multi-segment path: strip matching prefix segments
            if path.segments.len() > 1 {
                let prefix_segments: Vec<&str> = prefix_name.split("::").collect();
                let matches = prefix_segments.iter().zip(path.segments.iter())
                    .all(|(p, s)| p == s);
                if matches && path.segments.len() > prefix_segments.len() {
                    path.segments = path.segments[prefix_segments.len()..].to_vec();
                }
            }
            // Recurse into generic args
            for arg in args.iter_mut() {
                if let GenericArg::Type(inner) = arg {
                    strip_prefix(inner, prefix);
                }
            }
        }
        TypeRepr::Reference { inner, .. } => strip_prefix(inner, prefix),
        TypeRepr::Tuple(elements) => {
            for e in elements.iter_mut() { strip_prefix(e, prefix); }
        }
        TypeRepr::Slice(inner) => strip_prefix(inner, prefix),
        TypeRepr::Array { element, .. } => strip_prefix(element, prefix),
        TypeRepr::RawPointer { inner, .. } => strip_prefix(inner, prefix),
        TypeRepr::FnPointer { params, return_type, .. } => {
            for p in params.iter_mut() { strip_prefix(p, prefix); }
            strip_prefix(return_type, prefix);
        }
        TypeRepr::FnTrait { params, return_type, .. } => {
            for p in params.iter_mut() { strip_prefix(p, prefix); }
            strip_prefix(return_type, prefix);
        }
        TypeRepr::DynTrait { first_bound, additional_bounds, .. } => {
            strip_prefix(first_bound, prefix);
            for b in additional_bounds.iter_mut() { strip_prefix(b, prefix); }
        }
        TypeRepr::ImplTrait { first_bound, additional_bounds } => {
            strip_prefix(first_bound, prefix);
            for b in additional_bounds.iter_mut() { strip_prefix(b, prefix); }
        }
        TypeRepr::Projection { self_ty, trait_args, .. } => {
            strip_prefix(self_ty, prefix);
            for arg in trait_args.iter_mut() {
                if let GenericArg::Type(inner) = arg {
                    strip_prefix(inner, prefix);
                }
            }
        }
        _ => {}
    }
}
