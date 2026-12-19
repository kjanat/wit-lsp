use ast::HasSource;
use im::{OrdMap, Vector};

use crate::{
    Db, Text,
    access::{AnyFuncItemIndex, InterfaceIndex, NodeKind, Pointer, WorldIndex},
    ast::{self, AstNode, HasAttr, HasIdent as _},
    diagnostics::{
        Diagnostics, DuplicateName, Location, MultiplePackageDocs, SyntaxError, UnknownName,
    },
    hir,
    queries::{
        Ast, FilePath, Package, SourceFile, Workspace,
        metadata::{
            ConstructorMetadata, EnumMetadata, FlagsMetadata, FuncItemMetadata, HasDefinition,
            HasIdent, Ident, InlineInterfaceMetadata, InterfaceItemMetadata, InterfaceMetadata,
            MethodMetadata, RecordMetadata, ResourceMetadata, StaticMethodMetadata,
            TypeAliasMetadata, TypeDefinitionMetadata, VariantCaseMetadata, VariantMetadata,
            WorldMetadata,
        },
    },
};

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(dir = %pkg.dir(db).raw_path(db)))]
pub fn lower_package(db: &dyn Db, ws: Workspace, pkg: Package) -> hir::Package {
    let mut lowered = hir::Package {
        id: pkg.id(db),
        ..Default::default()
    };

    let meta = crate::queries::package_items(db, pkg);

    for (ix, world) in meta.worlds(db) {
        if let Some(world) = lower_world(db, ws, pkg, world) {
            lowered.worlds.insert(ix, world);
        }
    }

    for (ix, interface) in meta.interfaces(db) {
        if let Some(interface) = lower_interface(db, ws, pkg, interface) {
            lowered.interfaces.insert(ix, interface);
        }
    }

    lowered
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(dir = %pkg.dir(db).raw_path(db)))]
#[allow(
    dead_code,
    reason = "Registered with Salsa but not yet called by package lowering"
)]
pub(crate) fn lower_package_docs(db: &dyn Db, pkg: Package) -> Option<Text> {
    let mut all_docs = pkg.files(db).into_iter().filter_map(|f| {
        let tree = crate::queries::parse(db, f);
        let src = f.contents(db);
        let decl = tree.source_file(db).decl_opt()?;
        let docs = decl.docs(src)?;
        let location = Location::new(f.path(db), decl.range());
        Some((location, docs))
    });

    let (original_definition, docs) = all_docs.next()?;

    for (loc, _) in all_docs {
        let diag = MultiplePackageDocs {
            location: loc,
            original_definition,
        };
        Diagnostics::push(db, diag.into());
    }

    Some(docs)
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(dir = %pkg.dir(db).raw_path(db)))]
pub(crate) fn lower_world(
    db: &dyn Db,
    ws: Workspace,
    pkg: Package,
    meta: WorldMetadata,
) -> Option<hir::World> {
    let ptr = meta.ptr(db);
    let file = ws.file(db, ptr.file());
    let ast = crate::queries::parse(db, file);
    let node = ast.get(db, ptr);

    let type_definitions = meta
        .definitions(db)
        .into_iter()
        .filter_map(|item| lower_type_definition(db, ws, item))
        .collect();

    Some(hir::World {
        docs: node.docs(file.contents(db)),
        name: meta.name(db),
        type_definitions,
        inline_interfaces: meta
            .inline_interfaces(db)
            .filter_map(|meta| {
                lower_inline_interface(db, ws, meta).map(|interface| (meta.index(db), interface))
            })
            .collect(),
    })
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(dir = %pkg.dir(db).raw_path(db)))]
pub(crate) fn lower_interface(
    db: &dyn Db,
    ws: Workspace,
    pkg: Package,
    meta: InterfaceMetadata,
) -> Option<hir::Interface> {
    let ptr = meta.ptr(db);
    let file = ws.file(db, ptr.file());
    let ast = crate::queries::parse(db, file);
    let node = ast.get(db, ptr);

    let items = meta
        .items(db)
        .into_iter()
        .filter_map(|item| lower_interface_item(db, ws, item))
        .collect();

    Some(hir::Interface {
        docs: node.docs(file.contents(db)),
        name: meta.name(db),
        items,
    })
}

#[salsa::tracked]
pub(crate) fn lower_inline_interface(
    db: &dyn Db,
    ws: Workspace,
    meta: InlineInterfaceMetadata,
) -> Option<hir::Interface> {
    let _ = crate::queries::imported_types(db, ws, meta.index(db).into());
    let items = meta
        .items(db)
        .into_iter()
        .filter_map(|item| lower_interface_item(db, ws, item))
        .collect();
    Some(hir::Interface {
        name: meta.name(db)?,
        docs: None,
        items,
    })
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all)]
pub(crate) fn lower_interface_item(
    db: &dyn Db,
    ws: Workspace,
    meta: InterfaceItemMetadata,
) -> Option<hir::InterfaceItem> {
    match meta {
        InterfaceItemMetadata::Func(f) => lower_func_definition(db, ws, f).map(Into::into),
        InterfaceItemMetadata::Type(t) => lower_type_definition(db, ws, t).map(Into::into),
    }
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_func_definition(
    db: &dyn Db,
    ws: Workspace,
    meta: FuncItemMetadata,
) -> Option<hir::FuncItem> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    lower_func_ty(
        ctx,
        node.func_type()?,
        meta.name(db),
        AnyFuncItemIndex::Standalone(meta.index(db)),
        node.docs(ctx.src),
    )
}

#[derive(Copy, Clone)]
struct Context<'db> {
    db: &'db dyn Db,
    ws: Workspace,
    file: SourceFile,
    src: &'db str,
    ast: Ast,
}

impl<'db> Context<'db> {
    fn new<K>(db: &'db dyn Db, ws: Workspace, ptr: Pointer<K>) -> Self {
        let file = ws.file(db, ptr.file());
        let src = file.contents(db);
        let ast = crate::queries::parse(db, file);

        Context {
            db,
            ws,
            file,
            ast,
            src,
        }
    }

    fn path(self) -> FilePath {
        self.file.path(self.db)
    }

    fn get<K: NodeKind>(self, ptr: Pointer<K>) -> K::Ast<'db> {
        self.ast.get(self.db, ptr)
    }
}

fn lower_func_ty(
    ctx: Context<'_>,
    ty: ast::FuncType<'_>,
    name: Ident,
    index: AnyFuncItemIndex,
    docs: Option<Text>,
) -> Option<hir::FuncItem> {
    let params = ty.iter_param_lists().next()?;
    let params = lower_params(ctx, params)?;

    let return_value = ty
        .iter_result_lists()
        .next()
        .and_then(|ret| lower_return_value(ctx, ret));

    Some(hir::FuncItem {
        name,
        index,
        docs,
        is_async: ty.syntax().child(0).is_some_and(|n| n.kind() == "async"),
        params,
        return_value,
    })
}

fn lower_return_value(ctx: Context<'_>, node: ast::ResultList<'_>) -> Option<hir::ReturnValue> {
    let ty = if node.iter_named_types().next().is_some() {
        lower_named_result_list(ctx, node).unwrap_or(hir::ReturnValue::Single(hir::Type::Error))
    } else if let Some(ty) = node.iter_tys().next() {
        let ty = lower_type(ctx, ty).unwrap_or(hir::Type::Error);
        hir::ReturnValue::Single(ty)
    } else {
        // Syntax error - let's say the return type is an error. It's
        // not 100% correct, but at least we can make progress analysing
        // this function.
        hir::ReturnValue::Single(hir::Type::Error)
    };

    Some(ty)
}

fn lower_params(ctx: Context<'_>, node: ast::ParamList<'_>) -> Option<Vector<hir::Parameter>> {
    let mut params: Vector<(Location, hir::Parameter)> = Vector::new();

    for param in node.iter_named_types() {
        let location = Location::new(ctx.path(), param.range());

        let Some(param) = lower_param(ctx, param) else {
            continue;
        };

        if let Some((original_definition, _)) = params.iter().find(|(_, p)| p.name == param.name) {
            let diag = DuplicateName {
                name: param.name.raw(ctx.db).clone(),
                location,
                original_definition: *original_definition,
            };
            Diagnostics::push(ctx.db, diag.into());
        } else {
            params.push_back((location, param));
        }
    }

    Some(params.into_iter().map(|(_, p)| p).collect())
}

fn lower_named_result_list(
    ctx: Context<'_>,
    result_list: ast::ResultList<'_>,
) -> Option<hir::ReturnValue> {
    let mut names: OrdMap<Ident, (Location, hir::Type)> = OrdMap::new();

    for ret in result_list.iter_named_types() {
        let Some(name) = ret.identifier(ctx.src) else {
            continue;
        };
        let name = Ident::new(ctx.db, name.into());
        let ty = ret
            .type_()
            .and_then(|ty| lower_type(ctx, ty))
            .unwrap_or(hir::Type::Error);

        let location = Location::new(ctx.path(), ret.range());

        match names.entry(name) {
            im::ordmap::Entry::Occupied(entry) => {
                let (original_definition, _) = entry.get();
                let diag = crate::diagnostics::DuplicateName {
                    name: name.raw(ctx.db).clone(),
                    location,
                    original_definition: *original_definition,
                };
                Diagnostics::push(ctx.db, diag.into());
            }
            im::ordmap::Entry::Vacant(entry) => {
                entry.insert((location, ty));
            }
        }
    }

    let names = names
        .into_iter()
        .map(|(k, (_, ty))| (k.raw(ctx.db).clone(), ty))
        .collect();
    Some(hir::ReturnValue::Named(names))
}

fn lower_param(ctx: Context<'_>, param: ast::NamedType<'_>) -> Option<hir::Parameter> {
    let name = param.identifier(ctx.src)?;
    let name = Ident::new(ctx.db, name.into());

    let ty = param
        .type_()
        .and_then(|ty| lower_type(ctx, ty))
        .unwrap_or(hir::Type::Error);

    Some(hir::Parameter {
        name,
        docs: param.docs(ctx.src),
        ty,
    })
}

pub(crate) fn lower_type_definition(
    db: &dyn Db,
    ws: Workspace,
    meta: TypeDefinitionMetadata,
) -> Option<hir::TypeDefinition> {
    match meta {
        TypeDefinitionMetadata::Enum(item) => lower_enum(db, ws, item).map(Into::into),
        TypeDefinitionMetadata::Record(item) => lower_record(db, ws, item).map(Into::into),
        TypeDefinitionMetadata::Resource(item) => lower_resource(db, ws, item).map(Into::into),
        TypeDefinitionMetadata::Variant(item) => lower_variant(db, ws, item).map(Into::into),
        TypeDefinitionMetadata::Flags(item) => lower_flags(db, ws, item).map(Into::into),
        TypeDefinitionMetadata::Alias(item) => lower_type_alias(db, ws, item).map(Into::into),
    }
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_enum(db: &dyn Db, ws: Workspace, meta: EnumMetadata) -> Option<hir::Enum> {
    let ptr = meta.ptr(db);
    let file = ws.file(db, ptr.file());
    let src = file.contents(db);
    let ast = crate::queries::parse(db, file);
    let node = ast.get(db, ptr);

    let cases = cases(db, meta.cases(db), |c| hir::EnumCase {
        name: c.name(db),
        docs: ast.get(db, c.ptr(db)).docs(src),
    });

    Some(hir::Enum {
        name: meta.name(db),
        index: meta.index(db),
        docs: node.docs(src),
        cases,
    })
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_record(
    db: &dyn Db,
    ws: Workspace,
    meta: RecordMetadata,
) -> Option<hir::Record> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    let fields = cases(db, meta.fields(db), |f| {
        let node = ctx.get(f.ptr(db));
        hir::RecordField {
            name: f.name(db),
            docs: node.docs(ctx.src),
            ty: node
                .type_()
                .and_then(|ty| lower_type(ctx, ty))
                .unwrap_or(hir::Type::Error),
        }
    });

    Some(hir::Record {
        name: meta.name(db),
        index: meta.index(db),
        docs: node.docs(ctx.src),
        fields,
    })
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_resource(
    db: &dyn Db,
    ws: Workspace,
    meta: ResourceMetadata,
) -> Option<hir::Resource> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    let methods = meta
        .methods(db)
        .into_iter()
        .filter_map(|meta| lower_method(db, ws, meta))
        .collect();
    let static_methods = meta
        .static_methods(db)
        .into_iter()
        .filter_map(|meta| lower_static_method(db, ws, meta))
        .collect();

    let constructor = meta
        .constructor(db)
        .and_then(|meta| lower_constructor(db, ws, meta));

    Some(hir::Resource {
        name: meta.name(db),
        docs: node.docs(ctx.src),
        index: meta.index(db),
        constructor,
        methods,
        static_methods,
    })
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all)]
pub(crate) fn lower_constructor(
    db: &dyn Db,
    ws: Workspace,
    meta: ConstructorMetadata,
) -> Option<hir::Constructor> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    let params = node.iter_param_lists().next()?;
    let params = lower_params(ctx, params)?;

    Some(hir::Constructor {
        docs: node.docs(ctx.src),
        params,
        result: node
            .iter_result_lists()
            .next()
            .map(|list| Box::new(lower_constructor_result(ctx, list).unwrap_or(hir::Type::Error))),
    })
}

fn lower_constructor_result(ctx: Context<'_>, list: ast::ResultList<'_>) -> Option<hir::Type> {
    if super::parsing::has_syntax_error(list.syntax()) {
        return None;
    }
    let ty = super::parsing::constructor_result_type(list)?;
    if let Some(result) = ty.result_opt() {
        return resolve_result(ctx, result);
    }

    // Follow aliases for validation only. Keep the original reference in the HIR.
    let named = resolve_user_defined_type(ctx, ty.id_opt()?)?;
    let mut target = named.clone();
    let mut visited = std::collections::HashSet::new();
    while let hir::Type::UserDefinedType(reference) = target {
        let TypeDefinitionMetadata::Alias(alias) =
            super::namespace::type_metadata(ctx.db, ctx.ws, reference)?
        else {
            break;
        };
        if !visited.insert(alias.index(ctx.db)) {
            break;
        }
        target = lower_type_alias(ctx.db, ctx.ws, alias)?.ty;
    }
    match target {
        hir::Type::Result { ok: Some(_), .. } => Some(named),
        hir::Type::Error => None,
        _ => {
            let diag = SyntaxError {
                location: Location::new(ctx.path(), ty.range()),
                rule: Some("constructor result".into()),
            };
            Diagnostics::push(ctx.db, diag.into());
            None
        }
    }
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_method(
    db: &dyn Db,
    ws: Workspace,
    meta: MethodMetadata,
) -> Option<hir::ResourceMethod> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    lower_func_ty(
        ctx,
        node.func_type()?,
        meta.name(db),
        AnyFuncItemIndex::Method(meta.index(db)),
        node.docs(ctx.src),
    )
    .map(hir::ResourceMethod)
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_static_method(
    db: &dyn Db,
    ws: Workspace,
    meta: StaticMethodMetadata,
) -> Option<hir::StaticResourceMethod> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    lower_func_ty(
        ctx,
        node.iter_func_types().next()?,
        meta.name(db),
        AnyFuncItemIndex::StaticMethod(meta.index(db)),
        node.docs(ctx.src),
    )
    .map(hir::StaticResourceMethod)
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_variant(
    db: &dyn Db,
    ws: Workspace,
    meta: VariantMetadata,
) -> Option<hir::Variant> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    let cases = cases(db, meta.cases(db), |c| lower_variant_case(ctx, c));

    Some(hir::Variant {
        name: meta.name(db),
        index: meta.index(db),
        docs: node.docs(ctx.src),
        cases,
    })
}

fn lower_variant_case(ctx: Context<'_>, meta: VariantCaseMetadata) -> hir::VariantCase {
    let node = ctx.get(meta.ptr(ctx.db));
    let ty = node
        .type_opt()
        .map(|ty| lower_type(ctx, ty).unwrap_or(hir::Type::Error));

    hir::VariantCase {
        name: meta.ident(ctx.db),
        docs: node.docs(ctx.src),
        ty,
    }
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_flags(db: &dyn Db, ws: Workspace, meta: FlagsMetadata) -> Option<hir::Flags> {
    let ptr = meta.ptr(db);
    let file = ws.file(db, ptr.file());
    let src = file.contents(db);
    let ast = crate::queries::parse(db, file);
    let node = ast.get(db, ptr);

    let cases = cases(db, meta.cases(db), |c| hir::FlagsCase {
        name: c.name(db),
        docs: ast.get(db, c.ptr(db)).docs(src),
    });

    Some(hir::Flags {
        name: meta.name(db),
        index: meta.index(db),
        docs: node.docs(src),
        cases,
    })
}

fn cases<C, F, Ret>(db: &dyn Db, meta: impl IntoIterator<Item = C>, mut map: F) -> Vector<Ret>
where
    F: FnMut(C) -> Ret,
    C: HasIdent + HasDefinition + Clone,
    Ret: Clone,
{
    let mut cases: OrdMap<Ident, (Location, Ret)> = OrdMap::new();

    for case in meta {
        let name = case.ident(db);
        let location = case.definition(db);

        match cases.entry(name) {
            im::ordmap::Entry::Occupied(entry) => {
                let (original_definition, _) = entry.get();
                let diag = crate::diagnostics::DuplicateName {
                    name: name.raw(db).clone(),
                    location,
                    original_definition: *original_definition,
                };
                Diagnostics::push(db, diag.into());
            }
            im::ordmap::Entry::Vacant(entry) => {
                entry.insert((location, map(case)));
            }
        }
    }

    cases.into_iter().map(|(_, (_, v))| v).collect()
}

#[salsa::tracked]
#[tracing::instrument(level = "debug", skip_all, fields(name = %meta.name(db).raw(db)))]
pub(crate) fn lower_type_alias(
    db: &dyn Db,
    ws: Workspace,
    meta: TypeAliasMetadata,
) -> Option<hir::TypeAlias> {
    let ptr = meta.ptr(db);
    let ctx = Context::new(db, ws, ptr);
    let node = ctx.get(ptr);

    let ty = node.type_()?;
    let ty = lower_type(ctx, ty).unwrap_or(hir::Type::Error);

    Some(hir::TypeAlias {
        name: meta.name(db),
        index: meta.index(db),
        docs: node.docs(ctx.src),
        ty,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum TopLevelItem {
    World(WorldIndex, hir::World),
    Interface(InterfaceIndex, hir::Interface),
}

/// Resolve a [`ast::Ty`] into a [`hir::Type`]. If resolution fails for whatever
/// reason, [`None`] is returned.
fn lower_type(ctx: Context<'_>, node: ast::Ty<'_>) -> Option<hir::Type> {
    if let Some(builtin) = resolve_builtin(node.utf8_text(ctx.src)) {
        return Some(hir::Type::Builtin(builtin));
    }

    if let Some(future) = node.future_opt() {
        return Some(hir::Type::Future(lower_payload(ctx, future.ty_opt())?));
    }

    if let Some(stream) = node.stream_opt() {
        return Some(hir::Type::Stream(lower_payload(ctx, stream.ty_opt())?));
    }

    if let Some(map) = node.map_opt() {
        let key = resolve_builtin(map.key()?.utf8_text(ctx.src))?;
        let value = Box::new(lower_type(ctx, map.value()?)?);
        return Some(hir::Type::Map { key, value });
    }

    if let Some(list) = node.list_opt() {
        return resolve_list(ctx, list);
    }

    if let Some(result) = node.result_opt() {
        return resolve_result(ctx, result);
    }

    if let Some(option) = node.option_opt() {
        return resolve_option(ctx, option);
    }

    if let Some(handle) = node.handle_opt() {
        return resolve_handle(ctx, handle);
    }

    if let Some(tuple) = node.tuple_opt() {
        return resolve_tuple(ctx, tuple);
    }

    if let Some(ty) = node.id_opt() {
        return resolve_user_defined_type(ctx, ty);
    }

    None
}

fn resolve_handle(ctx: Context<'_>, handle: ast::Handle<'_>) -> Option<hir::Type> {
    let ty = handle.id()?;
    let borrowed = handle.utf8_text(ctx.src).starts_with("borrow");
    let ty = resolve_user_defined_type(ctx, ty)?;

    Some(hir::Type::Handle {
        ty: Box::new(ty),
        borrowed,
    })
}

fn resolve_tuple(ctx: Context<'_>, tuple: ast::Tuple<'_>) -> Option<hir::Type> {
    let mut elements = Vector::new();

    for ty in tuple.tuple_list().into_iter().flat_map(|t| t.iter_tys()) {
        if !ty.syntax().byte_range().is_empty() {
            elements.push_back(lower_type(ctx, ty)?);
        }
    }

    Some(hir::Type::Tuple(elements))
}

fn resolve_user_defined_type(ctx: Context<'_>, ty: ast::Id<'_>) -> Option<hir::Type> {
    let ident = ty.utf8_text(ctx.src);
    let location = Location::new(ctx.path(), ty.range());

    let name = Ident::from_ast(ctx.db, ty, ctx.src);
    if let Some(reference) =
        crate::queries::resolve_type(ctx.db, ctx.ws, ctx.file, ty.range().start_point, name)
    {
        return Some(hir::Type::UserDefinedType(reference));
    }

    let diag = UnknownName {
        name: ident.into(),
        location,
    };
    Diagnostics::push(ctx.db, diag.into());

    None
}

fn resolve_option(ctx: Context<'_>, option: ast::Option_<'_>) -> Option<hir::Type> {
    let ty = option.ty()?;
    let element = lower_type(ctx, ty)?;
    Some(hir::Type::Option(Box::new(element)))
}

// Distinguish an omitted payload from a present type that failed to resolve.
fn lower_payload(ctx: Context<'_>, ty: Option<ast::Ty<'_>>) -> Option<Option<Box<hir::Type>>> {
    match ty {
        Some(ty) => Some(Some(Box::new(lower_type(ctx, ty)?))),
        None => Some(None),
    }
}

fn resolve_result(ctx: Context<'_>, result: ast::Result_<'_>) -> Option<hir::Type> {
    let (ok, err) = result.payloads();
    Some(hir::Type::Result {
        ok: lower_payload(ctx, ok)?,
        err: lower_payload(ctx, err)?,
    })
}

fn resolve_list(ctx: Context<'_>, list: ast::List<'_>) -> Option<hir::Type> {
    let element = list.ty()?;
    let element = lower_type(ctx, element)?;
    let Some(size) = list.iter_sizes().next() else {
        return Some(hir::Type::List(Box::new(element)));
    };
    match size.utf8_text(ctx.src).parse::<u32>() {
        Ok(len) => Some(hir::Type::FixedLengthList(Box::new(element), len)),
        Err(_) => {
            let diag = SyntaxError {
                location: Location::new(ctx.path(), size.range()),
                rule: Some("list size".into()),
            };
            Diagnostics::push(ctx.db, diag.into());
            Some(hir::Type::Error)
        }
    }
}

fn resolve_builtin(name: &str) -> Option<hir::Builtin> {
    match name {
        "u8" => Some(hir::Builtin::U8),
        "u16" => Some(hir::Builtin::U16),
        "u32" => Some(hir::Builtin::U32),
        "u64" => Some(hir::Builtin::U64),
        "s8" => Some(hir::Builtin::I8),
        "s16" => Some(hir::Builtin::I16),
        "s32" => Some(hir::Builtin::I32),
        "s64" => Some(hir::Builtin::I64),
        "f32" | "float32" => Some(hir::Builtin::Float32),
        "f64" | "float64" => Some(hir::Builtin::Float64),
        "char" => Some(hir::Builtin::Char),
        "bool" => Some(hir::Builtin::Boolean),
        "string" => Some(hir::Builtin::String),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Compiler,
        diagnostics::Diagnostics,
        queries::{FilePath, SourceFile},
    };

    use super::*;

    macro_rules! lowering_tests {
        (
            $(
                $( #[$meta:meta] )*
                $name:ident : $contents:literal
            ),* $(,)?
        ) => {
            $(
                #[test]
                #[allow(unused_mut, unused_variables)]
                $( #[$meta] )*
                fn $name() {
                    let db = Compiler::default();

                    let file = SourceFile::new(
                        &db,
                        FilePath::new(&db, format!("{}.wit", stringify!($name)).into()),
                        $contents.into(),
                    );
                    let ws = Workspace::new(&db, [(file.path(&db), file)].into_iter().collect());

                    let ast = crate::queries::parse(&db, file);
                    eprintln!("{}", ast.root_node(&db).to_sexp());

                    let packages = crate::queries::workspace_packages(&db, ws);
                    let pkg = packages[0];
                    let got = super::lower_package(&db, ws, pkg);
                    let diags = super::lower_package::accumulated::<Diagnostics>(&db, ws, pkg);

                    assert!(diags.is_empty(), "{diags:#?}");

                    let mut settings = insta::Settings::clone_current();

                    #[derive(serde::Serialize)]
                    struct Info<'a> {
                        src: &'a str,
                        ast: String,
                    }
                    settings.set_info(&Info {
                        src: $contents,
                        ast: ast.root_node(&db).to_sexp(),
                    });
                    settings.set_omit_expression(true);

                    settings.bind(|| insta::assert_debug_snapshot!(got));
                }
            )*
        };
    }

    macro_rules! lowering_error_tests {
        (
            $(
                $( #[$meta:meta] )*
                $name:ident : $contents:literal
            ),* $(,)?
        ) => {
            $(
                #[test]
                #[allow(unused_mut, unused_variables)]
                $( #[$meta] )*
                fn $name() {
                    let db = Compiler::default();

                    let file = SourceFile::new(
                        &db,
                        FilePath::new(&db, format!("{}.wit", stringify!($name)).into()),
                        $contents.into(),
                    );
                    let ws = Workspace::new(&db, [(file.path(&db), file)].into_iter().collect());

                    let ast = crate::queries::parse(&db, file);

                    let packages = crate::queries::workspace_packages(&db, ws);
                    let pkg = packages[0];
                    let diags = super::lower_package::accumulated::<Diagnostics>(&db, ws, pkg);

                    assert_ne!(diags.len(), 0, "No diagnostics emitted");

                    #[derive(serde::Serialize)]
                    struct Info<'a> {
                        src: &'a str,
                        ast: String,
                    }

                    let mut settings = insta::Settings::clone_current();
                    settings.set_info(&Info {
                        src: $contents,
                        ast: ast.root_node(&db).to_sexp(),
                    });
                    settings.set_omit_expression(true);

                    settings.bind(|| insta::assert_debug_snapshot!(diags));
                }
            )*
        };
    }

    lowering_tests! {
        lower_an_empty_file: "",
        lower_package_with_docs: "/// This is a package.\npackage wasi:filesystem@1.2.3;",
        empty_interface: "interface empty {}" ,
        func_with_no_arguments: "interface i { f: func(); }",
        func_with_one_argument: "interface i { f: func(message: string); }",
        func_with_multiple_arguments: "interface i { f: func(first: u32, second: string, third: list<bool>); }",
        func_with_return_value: "interface i { f: func() -> bool; }",
        func_with_named_return_values: "interface i { f: func() -> (a: u32, b: option<string>); }",
        interface_with_builtin_type: "interface i { type x = u32; }",
        empty_enum: "interface i { enum empty {} }",
        enum_with_one_element: "interface i { enum foo { first } }",
        enum_with_multiple_elements: "interface i {
            /// This is an enum.
            enum foo {
                /// first case.
                first,
                /// Second case.
                /// and another
                /// doc-comment.
                second,
             }
         }",
        empty_flags: "interface i { flags empty {} }",
        flags_with_one_element: "interface i { flags foo { first } }",
        flags_with_multiple_elements: "interface i {
            /// This is a flags.
            flags foo {
                /// first case.
                first,
                /// Second case.
                /// and another
                /// doc-comment.
                second,
             }
         }",
        empty_tuple: "interface i { type x = tuple<>; }",
        tuple_with_single_element: "interface i { type x = tuple<string>; }",
        tuple_with_multiple_elements: "interface i { type x = tuple<string, bool, u32>; }",
        result_with_ok_and_error: "interface i { type x = result<bool, string>; }",
        bare_result: "interface i { type x = result; }",
        result_with_just_error: "interface i { type x = result<_, string>; }",
        list: "interface i { type x = list<u32>; }",
        option: "interface i { type x = option<u32>; }",
        empty_record: "interface i { record empty {} }",
        record_with_one_field: "interface i { record foo { field: string } }",
        record_with_kitchen_sink: "interface i {
            /// A very important record.
            record foo {
                /// The first field.
                first: string,
                /// The second field.
                second: u32,
                /// The third field.
                third: list<bool>,
             }
        }",
        empty_resource: "interface i { resource empty; }",
        empty_resource_with_braces: "interface i { resource empty {} }",
        resource_with_parameterless_constructor: "interface i { resource r { constructor(); } }",
        resource_with_constructor: "interface i { resource r { constructor(arg1: string, arg2: bool); } }",
        resource_with_fallible_constructor: "interface i { resource r { constructor() -> result<r, string>; } }",
        resource_with_method: "interface i { resource r { method: func(arg1: string, arg2: bool) -> u32; } }",
        resource_with_static_method: "interface i { resource r { method: static func(arg1: string, arg2: bool) -> u32; } }",
        empty_variant: "interface i { variant v {} }",
        varant_with_one_field: "interface i { variant v { case } }",
        varant_with_multiple_fields_and_payloads: "interface i {
            /// A variant.
            variant v {
                /// An integer.
                first(u32),
                /// A string.
                second(string),
                /// An empty variant.
                third,
            }
        }",

        empty_world: "world empty {}",
        world_defining_a_type: "world w { type x = u32; }",
        #[ignore = "Parse error"]
        world_with_function_import: "world console { import run: func(); }",
        #[ignore]
        world_with_interface_import: "world console { import run: interface {} }",
        #[ignore = "Parse error"]
        world_with_function_export: "world console { export run: func(); }",
        #[ignore]
        world_with_interface_export: "world console { export run: interface {} }",
        #[ignore]
        world_with_external_export: "world with-import {
            export wasi:filesystem/filesystem;
        }",
        #[ignore]
        world_with_external_import: "world with-import {
            import wasi:filesystem/filesystem;
        }"
    }

    #[test]
    fn constructor_preserves_named_result_reference() {
        for decl in [
            "type opened = result<r, string>;",
            "type opened = other; type other = result<r>;",
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "constructor.wit".into());
            let src = format!(
                "package example:demo; interface i {{ resource r {{ constructor() -> opened; }} {decl} }}"
            );
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            let pkg = crate::queries::workspace_packages(&db, ws)[0];
            let lowered = lower_package(&db, ws, pkg);
            let diagnostics = crate::diagnostics::check_all(&db, ws);
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
            let items = &lowered.interfaces.values().next().unwrap().items;
            let hir::InterfaceItem::Type(hir::TypeDefinition::Resource(resource)) = &items[0]
            else {
                panic!("expected resource");
            };
            let hir::InterfaceItem::Type(hir::TypeDefinition::TypeAlias(alias)) = &items[1] else {
                panic!("expected result alias");
            };
            let constructor = resource.constructor.as_ref().unwrap();
            assert!(matches!(constructor.result.as_deref(),
                Some(hir::Type::UserDefinedType(reference))
                    if reference.kind == hir::ItemReferenceKind::TypeAlias(alias.index)
            ));
        }
    }

    #[test]
    fn constructor_without_success_payload_has_error_type_and_one_diagnostic() {
        for ty in ["result<_, string>", "opened"] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "constructor.wit".into());
            let src = format!(
                "interface i {{ resource r {{ constructor() -> {ty}; }} type opened = result<_, string>; }}"
            );
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            let pkg = crate::queries::workspace_packages(&db, ws)[0];
            let lowered = lower_package(&db, ws, pkg);
            let diagnostics = crate::diagnostics::check_all(&db, ws);
            assert!(
                matches!(
                    diagnostics.as_slice(),
                    [crate::diagnostics::Diagnostic::SyntaxError(_)]
                ),
                "{diagnostics:?}"
            );
            let items = &lowered.interfaces.values().next().unwrap().items;
            let hir::InterfaceItem::Type(hir::TypeDefinition::Resource(resource)) = &items[0]
            else {
                panic!("expected resource");
            };
            assert_eq!(
                resource.constructor.as_ref().unwrap().result.as_deref(),
                Some(&hir::Type::Error),
                "{ty}"
            );
        }
    }

    #[test]
    fn constructor_rejects_names_that_do_not_resolve_to_results() {
        for decl in [
            "type opened = string;",
            "type opened = future<u32>;",
            "type opened = stream;",
            "type opened = map<string, u32>;",
            "type opened = result<_, string>;",
            "type opened = opened;",
            "record opened { value: string }",
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "constructor.wit".into());
            let src = format!("interface i {{ resource r {{ constructor() -> opened; }} {decl} }}");
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            assert!(crate::queries::parse::accumulated::<Diagnostics>(&db, file).is_empty());
            let diagnostics = crate::diagnostics::check_all(&db, ws);
            assert!(
                matches!(
                    diagnostics.as_slice(),
                    [crate::diagnostics::Diagnostic::SyntaxError(_)]
                ),
                "{decl}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn async_qualifier_is_preserved_on_functions_and_methods() {
        for qualifier in ["", "async "] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "async.wit".into());
            let src = format!(
                "interface i {{ f: {qualifier}func(); resource r {{
                m: {qualifier}func(); s: static {qualifier}func();
            }} }}"
            );
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            let pkg = crate::queries::workspace_packages(&db, ws)[0];
            let lowered = lower_package(&db, ws, pkg);
            assert!(crate::diagnostics::check_all(&db, ws).is_empty());
            let items = &lowered.interfaces.values().next().unwrap().items;
            let hir::InterfaceItem::Func(f) = &items[0] else {
                panic!("expected function")
            };
            let hir::InterfaceItem::Type(hir::TypeDefinition::Resource(r)) = &items[1] else {
                panic!("expected resource")
            };
            for func in [f, &r.methods[0].0, &r.static_methods[0].0] {
                assert_eq!(func.is_async, !qualifier.is_empty());
            }
        }
    }

    #[test]
    fn lower_container_types() {
        use hir::{Builtin, Type};
        for (ty, expected) in [
            ("list<u8>", Type::List(Box::new(Type::Builtin(Builtin::U8)))),
            (
                "list<u8, 4>",
                Type::FixedLengthList(Box::new(Type::Builtin(Builtin::U8)), 4),
            ),
            ("future", Type::Future(None)),
            ("stream", Type::Stream(None)),
            (
                "future<stream<map<string, u32>>>",
                Type::Future(Some(Box::new(Type::Stream(Some(Box::new(Type::Map {
                    key: Builtin::String,
                    value: Box::new(Type::Builtin(Builtin::U32)),
                })))))),
            ),
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "types.wit".into());
            let src = format!("interface i {{ type t = {ty}; }}");
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            let pkg = crate::queries::workspace_packages(&db, ws)[0];
            let lowered = lower_package(&db, ws, pkg);
            assert!(crate::diagnostics::check_all(&db, ws).is_empty());
            let item = &lowered.interfaces.values().next().unwrap().items[0];
            let hir::InterfaceItem::Type(hir::TypeDefinition::TypeAlias(alias)) = item else {
                panic!("expected type alias");
            };
            assert_eq!(alias.ty, expected, "{ty}");
        }
    }

    #[test]
    fn unknown_names_in_future_stream_and_map_payloads_are_diagnosed() {
        for ty in [
            "future<missing>",
            "stream<missing>",
            "map<string, missing>",
            "future<stream<map<u8, missing>>>",
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "types.wit".into());
            let src = format!("interface i {{ type t = {ty}; }}");
            let file = SourceFile::new(&db, path, src.into());
            let ws = Workspace::new(&db, OrdMap::unit(path, file));
            let diagnostics = crate::diagnostics::check_all(&db, ws);
            let [crate::diagnostics::Diagnostic::UnknownName(error)] = diagnostics.as_slice()
            else {
                panic!("{ty}: {diagnostics:?}");
            };
            assert_eq!(error.name, "missing");
        }
    }

    #[test]
    fn refer_to_user_defined_types() {
        for source in [
            "interface i { record r {} type x = list<r>; }",
            "interface first { record r {} } interface second { use first.{r}; type x = list<r>; }",
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "types.wit".into());
            let file = SourceFile::new(&db, path, source.into());
            let ws = Workspace::new(&db, [(path, file)].into_iter().collect());
            let pkg = crate::queries::workspace_packages(&db, ws)[0];
            let lowered = super::lower_package(&db, ws, pkg);
            assert!(super::lower_package::accumulated::<Diagnostics>(&db, ws, pkg).is_empty());
            let alias = lowered
                .interfaces
                .values()
                .flat_map(|interface| &interface.items)
                .find_map(|item| match item {
                    hir::InterfaceItem::Type(hir::TypeDefinition::TypeAlias(alias)) => Some(alias),
                    _ => None,
                })
                .unwrap();
            let hir::Type::List(element) = &alias.ty else {
                panic!("{:?}", alias.ty)
            };
            assert!(matches!(
                element.as_ref(),
                hir::Type::UserDefinedType(hir::ItemReference {
                    kind: hir::ItemReferenceKind::Record(_),
                    ..
                })
            ));
        }
    }

    lowering_error_tests! {
        syntax_errors_are_emitted: "#$",
        refer_to_unknown_type: "interface i { type x = this-does-not-exist; }",
        #[ignore]
        recursive_records_are_not_allowed: "interface i { record recursive { inner: recursive } }",
        #[ignore]
        reference_cycles_are_not_allowed: "interface i {
            record first { second: second }
            record second { first: first }
        }",
        duplicate_identifiers_within_interface: "interface i { record foo {} variant foo {} }",
        func_with_duplicate_parameters: "interface i { f: func(a: u32, a: u32); }",
        func_with_duplicate_named_return_values: "interface i { f: func() -> (a: u32, a: u32); }",
        duplicate_record_fields: "interface i { record r { field: u32, field: u32 } }",
        duplicate_variant_cases: "interface i { variant v { var(float32), var } }",
        duplicate_enum_cases: "interface i { enum e { field, field } }",
        duplicate_flags_cases: "interface i { flags f { field, field } }",
        duplicate_resource_methods: "interface i {
            resource r {
                method: func();
                method: static func();
            }
        }",
        resource_with_multiple_constructors: "interface i { resource r { constructor(); constructor(); }}",
    }
}
