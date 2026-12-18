use std::{collections::BTreeMap, path::PathBuf};

use clap::Parser;
use color_eyre::{Report, eyre::Context};
use heck::ToPascalCase;
use once_cell::sync::Lazy;
use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::utils;

static AST_GENERATED_PATH: Lazy<PathBuf> = Lazy::new(|| {
    utils::project_root()
        .join("crates")
        .join("wit-syntax")
        .join("src")
        .join("generated.rs")
});

const IDENT_BLACKLIST: &[&str] = &["type"];

macro_rules! format_ident {
    ($($token:tt)*) => {{
        let ident = quote::format_ident!($($token)*);

        if IDENT_BLACKLIST.iter().any(|s| ident == s) {
            quote::format_ident!("{ident}_")
        } else {
            ident
        }
    }};
}

#[derive(Debug, Clone, Parser)]
pub struct Ast {
    #[clap(short, long)]
    node_types: Option<PathBuf>,
    #[clap(short, long, default_value = AST_GENERATED_PATH.as_os_str())]
    out: PathBuf,
}

impl Ast {
    #[tracing::instrument(skip_all)]
    pub fn generate(self) -> Result<(), Report> {
        let Ast { node_types, out } = self;

        let node_types = match node_types {
            Some(path) => {
                tracing::debug!(path=%path.display(), "Reading node-types.json");
                std::fs::read_to_string(&path)
                    .with_context(|| format!("Unable to read \"{}\"", path.display()))?
            }
            None => tree_sitter_wit::NODE_TYPES.to_string(),
        };

        tracing::trace!(%node_types);

        let tokens = generate_ast(&node_types);
        let src = utils::format_rust(tokens);

        tracing::trace!(generated = src.as_str());

        utils::ensure_file_contents(out, src)?;

        Ok(())
    }
}

impl Default for Ast {
    fn default() -> Self {
        Ast {
            node_types: None,
            out: AST_GENERATED_PATH.clone(),
        }
    }
}

pub(crate) fn generate_ast(node_types: &str) -> TokenStream {
    let node_types: Vec<NodeType> = serde_json::from_str(node_types).unwrap();

    let (nodes, tokens): (Vec<_>, Vec<_>) = node_types.iter().partition(|n| n.named);

    let ast_nodes = nodes.iter().map(|n| generate_ast_node(n));
    let (keywords, punctuation): (Vec<_>, Vec<_>) = tokens
        .iter()
        .map(|t| t.kind.as_str())
        .partition(|t| t.chars().all(|c| c.is_alphanumeric()));

    quote! {
        //! Automatically generated code. DO NOT EDIT!

        /// Keywords used by the WIT language.
        pub const KEYWORDS: &[&str] = &[ #(#keywords),* ];

        /// Symbols and punctuation used by the WIT language.
        pub const PUNCTUATION: &[&str] = &[ #(#punctuation),* ];

        #( #ast_nodes )*

    }
}

fn rust_type_name(value: &str) -> Ident {
    let blacklist = ["option", "result"];

    if blacklist.contains(&value) {
        format_ident!("{}_", value.to_pascal_case())
    } else {
        format_ident!("{}", value.to_pascal_case())
    }
}

fn ast_node_impl(ident: &Ident, node: &NodeType) -> TokenStream {
    let kind = &node.kind;
    // Supertypes are invisible in the concrete tree. A supertype wraps
    // the same node as its concrete subtype, including nested supertypes.
    let matches = if node.subtypes.is_empty() {
        quote! { node.kind() == Self::NAME }
    } else {
        let types = node.subtypes.iter().map(FieldType::type_name);
        quote! { #( <#types as super::AstNode>::cast(node).is_some() )||* }
    };
    quote! {
        impl<'tree> super::AstNode<'tree> for #ident<'tree> {
            const NAME: &'static str = #kind;

            fn cast(node: tree_sitter::Node<'tree>) -> Option<Self>
            where
                Self: Sized
            {
                if #matches {
                    Some(#ident(node))
                } else {
                    None
                }
            }

            fn syntax(&self) -> tree_sitter::Node<'tree> { self.0 }
        }
    }
}

fn generate_ast_node(node: &NodeType) -> TokenStream {
    let kind = node.kind.as_str();
    let ident = rust_type_name(kind);
    let doc = format!("The `{kind}` node.");

    let ast_node_impl = ast_node_impl(&ident, node);
    let downcasts = node.subtypes.iter().map(|subtype| {
        let name = format_ident!("{}", subtype.kind);
        let ty = subtype.type_name();
        quote! {
            pub fn #name(self) -> Option<#ty<'tree>> {
                <#ty as super::AstNode>::cast(self.0)
            }
        }
    });

    let field_getters = node
        .fields
        .iter()
        .map(|(name, field)| field_getter(field, name));
    let child_getters = node.children.iter().flat_map(|field| {
        field
            .types
            .iter()
            .map(|ty| child_getter(ty, field.multiple, field.required))
    });

    let helper_trait_impls = generate_helper_trait_impls(&ident, node);

    quote! {
        #[doc = #doc]
        #[derive(Debug, Copy, Clone, PartialEq)]
        pub struct #ident<'tree>(pub(crate) tree_sitter::Node<'tree>);

        impl<'tree> #ident<'tree> {
            #(#downcasts)*
            #(#field_getters)*
            #(#child_getters)*
        }

        #helper_trait_impls

        #ast_node_impl
    }
}

fn generate_helper_trait_impls(ident: &Ident, node: &NodeType) -> TokenStream {
    let mut tokens = TokenStream::new();

    if let Some(Field { required: true, .. }) = node.fields.get("name") {
        tokens.extend(quote! {
            impl super::HasIdent for #ident<'_> {
                fn identifier(self, src: &str) -> Option<&str> {
                    let node = self.name()?;
                    let raw = node.0.utf8_text(src.as_bytes()).unwrap();
                    Some(crate::ident(raw))
                }
            }
        });
    }

    tokens
}

fn iterator_name(name: &str) -> Ident {
    if name == "body" {
        format_ident!("iter_bodies")
    } else if name.ends_with('s') {
        format_ident!("iter_{name}")
    } else {
        format_ident!("iter_{name}s")
    }
}

fn field_getter(field: &Field, name: &str) -> TokenStream {
    let item_types: Vec<_> = field.types.iter().filter(|ty| ty.named).collect();
    assert_eq!(
        item_types.len(),
        1,
        "The \"{name}\" getter can't be generated when there are multiple named types (item_types: {item_types:?})"
    );
    let item_ty = item_types[0].type_name();

    if field.multiple {
        let method_name = iterator_name(name);

        quote! {
            pub fn #method_name(self) -> impl Iterator<Item=#item_ty<'tree>> {
                let mut cursor = self.0.walk();
                let children: Vec<_> = self.0.children_by_field_name(#name, &mut cursor)
                    .filter_map(<#item_ty as super::AstNode>::cast)
                    .collect();
                children.into_iter()
            }
        }
    } else if !field.required {
        let method_name = format_ident!("{name}_opt");

        quote! {
            pub fn #method_name(&self) -> Option<#item_ty<'tree>> {
                self.0.child_by_field_name(#name).and_then(<#item_ty as super::AstNode>::cast)
            }
        }
    } else {
        let method_name = format_ident!("{name}");

        quote! {
            pub fn #method_name(&self) -> Option<#item_ty<'tree>> {
                self.0.child_by_field_name(#name).and_then(<#item_ty as super::AstNode>::cast)
            }
        }
    }
}

fn child_getter(item_ty: &FieldType, multiple: bool, required: bool) -> TokenStream {
    let name = &item_ty.kind;
    let item_ty = rust_type_name(name);

    if multiple {
        let method_name = iterator_name(name);

        quote! {
            pub fn #method_name(self) -> impl Iterator<Item=#item_ty<'tree>> {
                super::children(self.0)
                    .filter_map(<#item_ty as super::AstNode<'_>>::cast)
            }
        }
    } else if !required {
        let method_name = format_ident!("{name}_opt");

        quote! {
            pub fn #method_name(self) -> Option<#item_ty<'tree>> {
                super::children(self.0)
                    .filter_map(<#item_ty as super::AstNode<'_>>::cast)
                    .next()
            }
        }
    } else {
        let method_name = format_ident!("{name}");

        quote! {
            pub fn #method_name(self) -> Option<#item_ty<'tree>> {
                super::children(self.0)
                    .filter_map(<#item_ty as super::AstNode<'_>>::cast)
                    .next()
            }
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeType {
    #[serde(rename = "type")]
    kind: String,
    named: bool,
    #[serde(default)]
    fields: BTreeMap<String, Field>,
    children: Option<Field>,
    #[serde(default)]
    subtypes: Vec<FieldType>,
    #[serde(rename = "extra", default)]
    _extra: bool,
    #[serde(rename = "root", default)]
    _root: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    multiple: bool,
    required: bool,
    types: Vec<FieldType>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FieldType {
    #[serde(rename = "type")]
    kind: String,
    named: bool,
}

impl FieldType {
    fn type_name(&self) -> Ident {
        assert!(self.named);
        rust_type_name(&self.kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn ast_is_up_to_date() {
        let tokens = generate_ast(tree_sitter_wit::NODE_TYPES);
        let src = utils::format_rust(tokens);
        utils::ensure_file_contents(&*AST_GENERATED_PATH, src).unwrap();
    }
}
