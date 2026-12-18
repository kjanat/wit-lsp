//! Automatically generated code. DO NOT EDIT!
/// Keywords used by the WIT language.
pub const KEYWORDS: &[&str] = &[
    "as",
    "async",
    "bool",
    "borrow",
    "char",
    "constructor",
    "deprecated",
    "enum",
    "export",
    "f32",
    "f64",
    "feature",
    "flags",
    "func",
    "future",
    "import",
    "include",
    "interface",
    "list",
    "map",
    "option",
    "package",
    "record",
    "resource",
    "result",
    "s16",
    "s32",
    "s64",
    "s8",
    "since",
    "static",
    "stream",
    "string",
    "tuple",
    "type",
    "u16",
    "u32",
    "u64",
    "u8",
    "unstable",
    "use",
    "variant",
    "version",
    "with",
    "world",
];
/// Symbols and punctuation used by the WIT language.
pub const PUNCTUATION: &[&str] = &[
    "(",
    ")",
    "*/",
    ",",
    "->",
    ".",
    "/",
    "/*",
    "//",
    ":",
    ";",
    "<",
    "=",
    ">",
    "@",
    "_",
    "external-id",
    "{",
    "}",
];
///The `gate_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct GateItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> GateItem<'tree> {
    pub fn deprecated_gate(self) -> Option<DeprecatedGate<'tree>> {
        <DeprecatedGate as super::AstNode>::cast(self.0)
    }
    pub fn since_gate(self) -> Option<SinceGate<'tree>> {
        <SinceGate as super::AstNode>::cast(self.0)
    }
    pub fn unstable_gate(self) -> Option<UnstableGate<'tree>> {
        <UnstableGate as super::AstNode>::cast(self.0)
    }
}
impl<'tree> super::AstNode<'tree> for GateItem<'tree> {
    const NAME: &'static str = "gate_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if <DeprecatedGate as super::AstNode>::cast(node).is_some()
            || <SinceGate as super::AstNode>::cast(node).is_some()
            || <UnstableGate as super::AstNode>::cast(node).is_some()
        {
            Some(GateItem(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `package_items` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct PackageItems<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> PackageItems<'tree> {
    pub fn interface_item(self) -> Option<InterfaceItem<'tree>> {
        <InterfaceItem as super::AstNode>::cast(self.0)
    }
    pub fn toplevel_use_item(self) -> Option<ToplevelUseItem<'tree>> {
        <ToplevelUseItem as super::AstNode>::cast(self.0)
    }
    pub fn world_item(self) -> Option<WorldItem<'tree>> {
        <WorldItem as super::AstNode>::cast(self.0)
    }
}
impl<'tree> super::AstNode<'tree> for PackageItems<'tree> {
    const NAME: &'static str = "package_items";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if <InterfaceItem as super::AstNode>::cast(node).is_some()
            || <ToplevelUseItem as super::AstNode>::cast(node).is_some()
            || <WorldItem as super::AstNode>::cast(node).is_some()
        {
            Some(PackageItems(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `statement` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Statement<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Statement<'tree> {
    pub fn nested_package_definition(self) -> Option<NestedPackageDefinition<'tree>> {
        <NestedPackageDefinition as super::AstNode>::cast(self.0)
    }
    pub fn package_decl(self) -> Option<PackageDecl<'tree>> {
        <PackageDecl as super::AstNode>::cast(self.0)
    }
    pub fn package_items(self) -> Option<PackageItems<'tree>> {
        <PackageItems as super::AstNode>::cast(self.0)
    }
}
impl<'tree> super::AstNode<'tree> for Statement<'tree> {
    const NAME: &'static str = "statement";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if <NestedPackageDefinition as super::AstNode>::cast(node).is_some()
            || <PackageDecl as super::AstNode>::cast(node).is_some()
            || <PackageItems as super::AstNode>::cast(node).is_some()
        {
            Some(Statement(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `typedef_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct TypedefItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> TypedefItem<'tree> {
    pub fn enum_items(self) -> Option<EnumItems<'tree>> {
        <EnumItems as super::AstNode>::cast(self.0)
    }
    pub fn flags_items(self) -> Option<FlagsItems<'tree>> {
        <FlagsItems as super::AstNode>::cast(self.0)
    }
    pub fn record_item(self) -> Option<RecordItem<'tree>> {
        <RecordItem as super::AstNode>::cast(self.0)
    }
    pub fn resource_item(self) -> Option<ResourceItem<'tree>> {
        <ResourceItem as super::AstNode>::cast(self.0)
    }
    pub fn type_item(self) -> Option<TypeItem<'tree>> {
        <TypeItem as super::AstNode>::cast(self.0)
    }
    pub fn variant_items(self) -> Option<VariantItems<'tree>> {
        <VariantItems as super::AstNode>::cast(self.0)
    }
}
impl<'tree> super::AstNode<'tree> for TypedefItem<'tree> {
    const NAME: &'static str = "typedef_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if <EnumItems as super::AstNode>::cast(node).is_some()
            || <FlagsItems as super::AstNode>::cast(node).is_some()
            || <RecordItem as super::AstNode>::cast(node).is_some()
            || <ResourceItem as super::AstNode>::cast(node).is_some()
            || <TypeItem as super::AstNode>::cast(node).is_some()
            || <VariantItems as super::AstNode>::cast(node).is_some()
        {
            Some(TypedefItem(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `world_definition` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct WorldDefinition<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> WorldDefinition<'tree> {
    pub fn export_item(self) -> Option<ExportItem<'tree>> {
        <ExportItem as super::AstNode>::cast(self.0)
    }
    pub fn import_item(self) -> Option<ImportItem<'tree>> {
        <ImportItem as super::AstNode>::cast(self.0)
    }
    pub fn include_item(self) -> Option<IncludeItem<'tree>> {
        <IncludeItem as super::AstNode>::cast(self.0)
    }
    pub fn typedef_item(self) -> Option<TypedefItem<'tree>> {
        <TypedefItem as super::AstNode>::cast(self.0)
    }
    pub fn use_item(self) -> Option<UseItem<'tree>> {
        <UseItem as super::AstNode>::cast(self.0)
    }
}
impl<'tree> super::AstNode<'tree> for WorldDefinition<'tree> {
    const NAME: &'static str = "world_definition";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if <ExportItem as super::AstNode>::cast(node).is_some()
            || <ImportItem as super::AstNode>::cast(node).is_some()
            || <IncludeItem as super::AstNode>::cast(node).is_some()
            || <TypedefItem as super::AstNode>::cast(node).is_some()
            || <UseItem as super::AstNode>::cast(node).is_some()
        {
            Some(WorldDefinition(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `alias_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct AliasItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> AliasItem<'tree> {
    pub fn alias(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("alias").and_then(<Id as super::AstNode>::cast)
    }
    pub fn path(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("path").and_then(<Id as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for AliasItem<'tree> {
    const NAME: &'static str = "alias_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(AliasItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `block_comment` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct BlockComment<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> BlockComment<'tree> {
    pub fn doc_opt(&self) -> Option<DocComment<'tree>> {
        self.0.child_by_field_name("doc").and_then(<DocComment as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for BlockComment<'tree> {
    const NAME: &'static str = "block_comment";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(BlockComment(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `body` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Body<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Body<'tree> {
    pub fn iter_enum_cases(self) -> impl Iterator<Item = EnumCase<'tree>> {
        super::children(self.0).filter_map(<EnumCase as super::AstNode<'_>>::cast)
    }
    pub fn iter_external_ids(self) -> impl Iterator<Item = ExternalId<'tree>> {
        super::children(self.0).filter_map(<ExternalId as super::AstNode<'_>>::cast)
    }
    pub fn iter_flags_fields(self) -> impl Iterator<Item = FlagsField<'tree>> {
        super::children(self.0).filter_map(<FlagsField as super::AstNode<'_>>::cast)
    }
    pub fn iter_func_items(self) -> impl Iterator<Item = FuncItem<'tree>> {
        super::children(self.0).filter_map(<FuncItem as super::AstNode<'_>>::cast)
    }
    pub fn iter_gate_items(self) -> impl Iterator<Item = GateItem<'tree>> {
        super::children(self.0).filter_map(<GateItem as super::AstNode<'_>>::cast)
    }
    pub fn iter_record_fields(self) -> impl Iterator<Item = RecordField<'tree>> {
        super::children(self.0).filter_map(<RecordField as super::AstNode<'_>>::cast)
    }
    pub fn iter_resource_methods(self) -> impl Iterator<Item = ResourceMethod<'tree>> {
        super::children(self.0).filter_map(<ResourceMethod as super::AstNode<'_>>::cast)
    }
    pub fn iter_variant_cases(self) -> impl Iterator<Item = VariantCase<'tree>> {
        super::children(self.0).filter_map(<VariantCase as super::AstNode<'_>>::cast)
    }
    pub fn iter_world_definitions(self) -> impl Iterator<Item = WorldDefinition<'tree>> {
        super::children(self.0).filter_map(<WorldDefinition as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for Body<'tree> {
    const NAME: &'static str = "body";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Body(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `decl_head` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct DeclHead<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> DeclHead<'tree> {
    pub fn iter_ids(self) -> impl Iterator<Item = Id<'tree>> {
        super::children(self.0).filter_map(<Id as super::AstNode<'_>>::cast)
    }
    pub fn iter_versions(self) -> impl Iterator<Item = Version<'tree>> {
        super::children(self.0).filter_map(<Version as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for DeclHead<'tree> {
    const NAME: &'static str = "decl_head";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(DeclHead(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `definitions` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Definitions<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Definitions<'tree> {
    pub fn iter_include_names_items(
        self,
    ) -> impl Iterator<Item = IncludeNamesItem<'tree>> {
        super::children(self.0)
            .filter_map(<IncludeNamesItem as super::AstNode<'_>>::cast)
    }
    pub fn iter_use_names_items(self) -> impl Iterator<Item = UseNamesItem<'tree>> {
        super::children(self.0).filter_map(<UseNamesItem as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for Definitions<'tree> {
    const NAME: &'static str = "definitions";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Definitions(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `deprecated_gate` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct DeprecatedGate<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> DeprecatedGate<'tree> {
    pub fn version(self) -> Option<Version<'tree>> {
        super::children(self.0).filter_map(<Version as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for DeprecatedGate<'tree> {
    const NAME: &'static str = "deprecated_gate";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(DeprecatedGate(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `enum_items` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct EnumItems<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> EnumItems<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn body(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for EnumItems<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for EnumItems<'tree> {
    const NAME: &'static str = "enum_items";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(EnumItems(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `export_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ExportItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ExportItem<'tree> {
    pub fn name_opt(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn iter_extern_types(self) -> impl Iterator<Item = ExternType<'tree>> {
        super::children(self.0).filter_map(<ExternType as super::AstNode<'_>>::cast)
    }
    pub fn iter_external_ids(self) -> impl Iterator<Item = ExternalId<'tree>> {
        super::children(self.0).filter_map(<ExternalId as super::AstNode<'_>>::cast)
    }
    pub fn iter_use_paths(self) -> impl Iterator<Item = UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ExportItem<'tree> {
    const NAME: &'static str = "export_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ExportItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `extern_type` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ExternType<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ExternType<'tree> {
    pub fn body(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
    pub fn func_type(self) -> Option<FuncType<'tree>> {
        super::children(self.0).filter_map(<FuncType as super::AstNode<'_>>::cast).next()
    }
    pub fn use_path(self) -> Option<UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for ExternType<'tree> {
    const NAME: &'static str = "extern_type";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ExternType(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `external_id` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ExternalId<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ExternalId<'tree> {
    pub fn id(&self) -> Option<StringLiteral<'tree>> {
        self.0
            .child_by_field_name("id")
            .and_then(<StringLiteral as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ExternalId<'tree> {
    const NAME: &'static str = "external_id";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ExternalId(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `flags_items` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FlagsItems<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> FlagsItems<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn body(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for FlagsItems<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for FlagsItems<'tree> {
    const NAME: &'static str = "flags_items";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(FlagsItems(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `func_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FuncItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> FuncItem<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn func_type(self) -> Option<FuncType<'tree>> {
        super::children(self.0).filter_map(<FuncType as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for FuncItem<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for FuncItem<'tree> {
    const NAME: &'static str = "func_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(FuncItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `func_type` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FuncType<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> FuncType<'tree> {
    pub fn iter_param_lists(self) -> impl Iterator<Item = ParamList<'tree>> {
        super::children(self.0).filter_map(<ParamList as super::AstNode<'_>>::cast)
    }
    pub fn iter_result_lists(self) -> impl Iterator<Item = ResultList<'tree>> {
        super::children(self.0).filter_map(<ResultList as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for FuncType<'tree> {
    const NAME: &'static str = "func_type";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(FuncType(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `future` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Future<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Future<'tree> {
    pub fn ty_opt(self) -> Option<Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for Future<'tree> {
    const NAME: &'static str = "future";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Future(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `handle` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Handle<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Handle<'tree> {
    pub fn id(self) -> Option<Id<'tree>> {
        super::children(self.0).filter_map(<Id as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for Handle<'tree> {
    const NAME: &'static str = "handle";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Handle(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `import_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ImportItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ImportItem<'tree> {
    pub fn name_opt(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn iter_extern_types(self) -> impl Iterator<Item = ExternType<'tree>> {
        super::children(self.0).filter_map(<ExternType as super::AstNode<'_>>::cast)
    }
    pub fn iter_external_ids(self) -> impl Iterator<Item = ExternalId<'tree>> {
        super::children(self.0).filter_map(<ExternalId as super::AstNode<'_>>::cast)
    }
    pub fn iter_use_paths(self) -> impl Iterator<Item = UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ImportItem<'tree> {
    const NAME: &'static str = "import_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ImportItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `include_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct IncludeItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> IncludeItem<'tree> {
    pub fn iter_definitions(self) -> impl Iterator<Item = Definitions<'tree>> {
        super::children(self.0).filter_map(<Definitions as super::AstNode<'_>>::cast)
    }
    pub fn iter_use_paths(self) -> impl Iterator<Item = UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for IncludeItem<'tree> {
    const NAME: &'static str = "include_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(IncludeItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `include_names_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct IncludeNamesItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> IncludeNamesItem<'tree> {
    pub fn alias(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("alias").and_then(<Id as super::AstNode>::cast)
    }
    pub fn path(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("path").and_then(<Id as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for IncludeNamesItem<'tree> {
    const NAME: &'static str = "include_names_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(IncludeNamesItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `interface_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct InterfaceItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> InterfaceItem<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn iter_bodies(self) -> impl Iterator<Item = Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast)
    }
    pub fn iter_gate_items(self) -> impl Iterator<Item = GateItem<'tree>> {
        super::children(self.0).filter_map(<GateItem as super::AstNode<'_>>::cast)
    }
}
impl super::HasIdent for InterfaceItem<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for InterfaceItem<'tree> {
    const NAME: &'static str = "interface_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(InterfaceItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `kt` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Kt<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Kt<'tree> {}
impl<'tree> super::AstNode<'tree> for Kt<'tree> {
    const NAME: &'static str = "kt";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Kt(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `line_comment` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct LineComment<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> LineComment<'tree> {
    pub fn doc_opt(&self) -> Option<DocComment<'tree>> {
        self.0.child_by_field_name("doc").and_then(<DocComment as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for LineComment<'tree> {
    const NAME: &'static str = "line_comment";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(LineComment(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `list` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct List<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> List<'tree> {
    pub fn iter_sizes(self) -> impl Iterator<Item = Uint<'tree>> {
        let mut cursor = self.0.walk();
        let children: Vec<_> = self
            .0
            .children_by_field_name("size", &mut cursor)
            .filter_map(<Uint as super::AstNode>::cast)
            .collect();
        children.into_iter()
    }
    pub fn ty(self) -> Option<Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for List<'tree> {
    const NAME: &'static str = "list";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(List(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `map` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Map<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Map<'tree> {
    pub fn key(&self) -> Option<Kt<'tree>> {
        self.0.child_by_field_name("key").and_then(<Kt as super::AstNode>::cast)
    }
    pub fn value(&self) -> Option<Ty<'tree>> {
        self.0.child_by_field_name("value").and_then(<Ty as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for Map<'tree> {
    const NAME: &'static str = "map";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Map(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `named_type` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct NamedType<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> NamedType<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn type_(&self) -> Option<Ty<'tree>> {
        self.0.child_by_field_name("type").and_then(<Ty as super::AstNode>::cast)
    }
}
impl super::HasIdent for NamedType<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for NamedType<'tree> {
    const NAME: &'static str = "named_type";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(NamedType(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `nested_package_definition` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct NestedPackageDefinition<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> NestedPackageDefinition<'tree> {
    pub fn iter_decl_heads(self) -> impl Iterator<Item = DeclHead<'tree>> {
        super::children(self.0).filter_map(<DeclHead as super::AstNode<'_>>::cast)
    }
    pub fn iter_package_items(self) -> impl Iterator<Item = PackageItems<'tree>> {
        super::children(self.0).filter_map(<PackageItems as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for NestedPackageDefinition<'tree> {
    const NAME: &'static str = "nested_package_definition";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME {
            Some(NestedPackageDefinition(node))
        } else {
            None
        }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `option` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Option_<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Option_<'tree> {
    pub fn ty(self) -> Option<Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for Option_<'tree> {
    const NAME: &'static str = "option";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Option_(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `package_decl` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct PackageDecl<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> PackageDecl<'tree> {
    pub fn decl_head(self) -> Option<DeclHead<'tree>> {
        super::children(self.0).filter_map(<DeclHead as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for PackageDecl<'tree> {
    const NAME: &'static str = "package_decl";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(PackageDecl(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `param_list` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ParamList<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ParamList<'tree> {
    pub fn iter_named_types(self) -> impl Iterator<Item = NamedType<'tree>> {
        super::children(self.0).filter_map(<NamedType as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ParamList<'tree> {
    const NAME: &'static str = "param_list";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ParamList(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `record_field` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct RecordField<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> RecordField<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn type_(&self) -> Option<Ty<'tree>> {
        self.0.child_by_field_name("type").and_then(<Ty as super::AstNode>::cast)
    }
}
impl super::HasIdent for RecordField<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for RecordField<'tree> {
    const NAME: &'static str = "record_field";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(RecordField(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `record_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct RecordItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> RecordItem<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn body(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for RecordItem<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for RecordItem<'tree> {
    const NAME: &'static str = "record_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(RecordItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `resource_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ResourceItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ResourceItem<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn body_opt(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for ResourceItem<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for ResourceItem<'tree> {
    const NAME: &'static str = "resource_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ResourceItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `resource_method` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ResourceMethod<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ResourceMethod<'tree> {
    pub fn name_opt(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn iter_func_items(self) -> impl Iterator<Item = FuncItem<'tree>> {
        super::children(self.0).filter_map(<FuncItem as super::AstNode<'_>>::cast)
    }
    pub fn iter_func_types(self) -> impl Iterator<Item = FuncType<'tree>> {
        super::children(self.0).filter_map(<FuncType as super::AstNode<'_>>::cast)
    }
    pub fn iter_param_lists(self) -> impl Iterator<Item = ParamList<'tree>> {
        super::children(self.0).filter_map(<ParamList as super::AstNode<'_>>::cast)
    }
    pub fn iter_result_lists(self) -> impl Iterator<Item = ResultList<'tree>> {
        super::children(self.0).filter_map(<ResultList as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ResourceMethod<'tree> {
    const NAME: &'static str = "resource_method";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ResourceMethod(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `result` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Result_<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Result_<'tree> {
    pub fn iter_tys(self) -> impl Iterator<Item = Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for Result_<'tree> {
    const NAME: &'static str = "result";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Result_(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `result_list` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ResultList<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ResultList<'tree> {
    pub fn iter_named_types(self) -> impl Iterator<Item = NamedType<'tree>> {
        super::children(self.0).filter_map(<NamedType as super::AstNode<'_>>::cast)
    }
    pub fn iter_tys(self) -> impl Iterator<Item = Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for ResultList<'tree> {
    const NAME: &'static str = "result_list";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ResultList(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `since_gate` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SinceGate<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> SinceGate<'tree> {
    pub fn version(self) -> Option<Version<'tree>> {
        super::children(self.0).filter_map(<Version as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for SinceGate<'tree> {
    const NAME: &'static str = "since_gate";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(SinceGate(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `source_file` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SourceFile<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> SourceFile<'tree> {
    pub fn iter_statements(self) -> impl Iterator<Item = Statement<'tree>> {
        super::children(self.0).filter_map(<Statement as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for SourceFile<'tree> {
    const NAME: &'static str = "source_file";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(SourceFile(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `stream` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Stream<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Stream<'tree> {
    pub fn ty_opt(self) -> Option<Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for Stream<'tree> {
    const NAME: &'static str = "stream";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Stream(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `toplevel_use_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ToplevelUseItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> ToplevelUseItem<'tree> {
    pub fn alias_opt(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("alias").and_then(<Id as super::AstNode>::cast)
    }
    pub fn use_path(self) -> Option<UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for ToplevelUseItem<'tree> {
    const NAME: &'static str = "toplevel_use_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(ToplevelUseItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `tuple` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Tuple<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Tuple<'tree> {
    pub fn tuple_list(self) -> Option<TupleList<'tree>> {
        super::children(self.0)
            .filter_map(<TupleList as super::AstNode<'_>>::cast)
            .next()
    }
}
impl<'tree> super::AstNode<'tree> for Tuple<'tree> {
    const NAME: &'static str = "tuple";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Tuple(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `tuple_list` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct TupleList<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> TupleList<'tree> {
    pub fn iter_tys(self) -> impl Iterator<Item = Ty<'tree>> {
        super::children(self.0).filter_map(<Ty as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for TupleList<'tree> {
    const NAME: &'static str = "tuple_list";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(TupleList(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `ty` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Ty<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Ty<'tree> {
    pub fn future_opt(self) -> Option<Future<'tree>> {
        super::children(self.0).filter_map(<Future as super::AstNode<'_>>::cast).next()
    }
    pub fn handle_opt(self) -> Option<Handle<'tree>> {
        super::children(self.0).filter_map(<Handle as super::AstNode<'_>>::cast).next()
    }
    pub fn id_opt(self) -> Option<Id<'tree>> {
        super::children(self.0).filter_map(<Id as super::AstNode<'_>>::cast).next()
    }
    pub fn list_opt(self) -> Option<List<'tree>> {
        super::children(self.0).filter_map(<List as super::AstNode<'_>>::cast).next()
    }
    pub fn map_opt(self) -> Option<Map<'tree>> {
        super::children(self.0).filter_map(<Map as super::AstNode<'_>>::cast).next()
    }
    pub fn option_opt(self) -> Option<Option_<'tree>> {
        super::children(self.0).filter_map(<Option_ as super::AstNode<'_>>::cast).next()
    }
    pub fn result_opt(self) -> Option<Result_<'tree>> {
        super::children(self.0).filter_map(<Result_ as super::AstNode<'_>>::cast).next()
    }
    pub fn stream_opt(self) -> Option<Stream<'tree>> {
        super::children(self.0).filter_map(<Stream as super::AstNode<'_>>::cast).next()
    }
    pub fn tuple_opt(self) -> Option<Tuple<'tree>> {
        super::children(self.0).filter_map(<Tuple as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for Ty<'tree> {
    const NAME: &'static str = "ty";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Ty(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `type_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct TypeItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> TypeItem<'tree> {
    pub fn alias(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("alias").and_then(<Id as super::AstNode>::cast)
    }
    pub fn type_(&self) -> Option<Ty<'tree>> {
        self.0.child_by_field_name("type").and_then(<Ty as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for TypeItem<'tree> {
    const NAME: &'static str = "type_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(TypeItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `unstable_gate` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct UnstableGate<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> UnstableGate<'tree> {
    pub fn feature(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("feature").and_then(<Id as super::AstNode>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for UnstableGate<'tree> {
    const NAME: &'static str = "unstable_gate";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(UnstableGate(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `use_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct UseItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> UseItem<'tree> {
    pub fn iter_definitions(self) -> impl Iterator<Item = Definitions<'tree>> {
        super::children(self.0).filter_map(<Definitions as super::AstNode<'_>>::cast)
    }
    pub fn iter_use_paths(self) -> impl Iterator<Item = UsePath<'tree>> {
        super::children(self.0).filter_map(<UsePath as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for UseItem<'tree> {
    const NAME: &'static str = "use_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(UseItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `use_names_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct UseNamesItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> UseNamesItem<'tree> {
    pub fn alias_item(self) -> Option<AliasItem<'tree>> {
        super::children(self.0)
            .filter_map(<AliasItem as super::AstNode<'_>>::cast)
            .next()
    }
    pub fn id(self) -> Option<Id<'tree>> {
        super::children(self.0).filter_map(<Id as super::AstNode<'_>>::cast).next()
    }
}
impl<'tree> super::AstNode<'tree> for UseNamesItem<'tree> {
    const NAME: &'static str = "use_names_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(UseNamesItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `use_path` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct UsePath<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> UsePath<'tree> {
    pub fn iter_ids(self) -> impl Iterator<Item = Id<'tree>> {
        super::children(self.0).filter_map(<Id as super::AstNode<'_>>::cast)
    }
    pub fn iter_versions(self) -> impl Iterator<Item = Version<'tree>> {
        super::children(self.0).filter_map(<Version as super::AstNode<'_>>::cast)
    }
}
impl<'tree> super::AstNode<'tree> for UsePath<'tree> {
    const NAME: &'static str = "use_path";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(UsePath(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `variant_case` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct VariantCase<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> VariantCase<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn type_opt(&self) -> Option<Ty<'tree>> {
        self.0.child_by_field_name("type").and_then(<Ty as super::AstNode>::cast)
    }
}
impl super::HasIdent for VariantCase<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for VariantCase<'tree> {
    const NAME: &'static str = "variant_case";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(VariantCase(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `variant_items` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct VariantItems<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> VariantItems<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn body(self) -> Option<Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast).next()
    }
}
impl super::HasIdent for VariantItems<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for VariantItems<'tree> {
    const NAME: &'static str = "variant_items";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(VariantItems(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `world_item` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct WorldItem<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> WorldItem<'tree> {
    pub fn name(&self) -> Option<Id<'tree>> {
        self.0.child_by_field_name("name").and_then(<Id as super::AstNode>::cast)
    }
    pub fn iter_bodies(self) -> impl Iterator<Item = Body<'tree>> {
        super::children(self.0).filter_map(<Body as super::AstNode<'_>>::cast)
    }
    pub fn iter_gate_items(self) -> impl Iterator<Item = GateItem<'tree>> {
        super::children(self.0).filter_map(<GateItem as super::AstNode<'_>>::cast)
    }
}
impl super::HasIdent for WorldItem<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        let node = self.name()?;
        let raw = node.0.utf8_text(src.as_bytes()).unwrap();
        Some(crate::ident(raw))
    }
}
impl<'tree> super::AstNode<'tree> for WorldItem<'tree> {
    const NAME: &'static str = "world_item";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(WorldItem(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `doc_comment` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct DocComment<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> DocComment<'tree> {}
impl<'tree> super::AstNode<'tree> for DocComment<'tree> {
    const NAME: &'static str = "doc_comment";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(DocComment(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `enum_case` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct EnumCase<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> EnumCase<'tree> {}
impl<'tree> super::AstNode<'tree> for EnumCase<'tree> {
    const NAME: &'static str = "enum_case";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(EnumCase(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `flags_field` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FlagsField<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> FlagsField<'tree> {}
impl<'tree> super::AstNode<'tree> for FlagsField<'tree> {
    const NAME: &'static str = "flags_field";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(FlagsField(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `id` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Id<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Id<'tree> {}
impl<'tree> super::AstNode<'tree> for Id<'tree> {
    const NAME: &'static str = "id";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Id(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `string_literal` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct StringLiteral<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> StringLiteral<'tree> {}
impl<'tree> super::AstNode<'tree> for StringLiteral<'tree> {
    const NAME: &'static str = "string_literal";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(StringLiteral(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `uint` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Uint<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Uint<'tree> {}
impl<'tree> super::AstNode<'tree> for Uint<'tree> {
    const NAME: &'static str = "uint";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Uint(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
///The `version` node.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Version<'tree>(pub(crate) tree_sitter::Node<'tree>);
impl<'tree> Version<'tree> {}
impl<'tree> super::AstNode<'tree> for Version<'tree> {
    const NAME: &'static str = "version";
    fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
    where
        Self: Sized,
    {
        if node.kind() == Self::NAME { Some(Version(node)) } else { None }
    }
    fn syntax(&self) -> tree_sitter::Node<'tree> {
        self.0
    }
}
