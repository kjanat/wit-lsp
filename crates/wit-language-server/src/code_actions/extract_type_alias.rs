use wit_compiler::ast::{self, AstNode, HasSource};

use crate::code_actions::{Action, CodeActionContext, TextEdit};

const TYPE_COMPLEXITY_THRESHOLD: usize = 3;

/// # Extract Type Alias
///
/// Extract a generic type (e.g. `list<tuple<string, string>>`) into a type
/// alias.
pub(crate) fn extract_type_alias_action(ctx: &CodeActionContext<'_>) -> Option<Action> {
    let ty: ast::Ty<'_> = ctx.next_ancestor()?;

    let mut cursor = ty.syntax().walk();

    let type_complexity =
        wit_compiler::traverse::cursor(&mut cursor, wit_compiler::traverse::Order::Pre)
            .filter(|&node| ast::Ty::cast(node).is_some())
            .count();

    if type_complexity < TYPE_COMPLEXITY_THRESHOLD {
        return None;
    }

    let parent_item = std::iter::successors(ty.syntax().parent(), |n| n.parent()).find(|node| {
        node.parent().is_some_and(|body| {
            body.kind() == "body"
                && body.parent().is_some_and(|parent| {
                    matches!(
                        parent.kind(),
                        "interface_item" | "world_item" | "extern_type"
                    )
                })
        })
    })?;

    // Documentation and attributes precede the declaration as siblings.
    // Inserting between them and the item would attach them to the new alias.
    let first = std::iter::successors(parent_item.prev_sibling(), |n| n.prev_sibling())
        .take_while(|n| {
            ast::Comment::cast(*n).is_some()
                || ast::GateItem::cast(*n).is_some()
                || n.kind() == "external_id"
        })
        // Look through ordinary comments for gates without moving the
        // insertion point ahead of unrelated comments on preceding items.
        .filter(|n| ast::Comment::cast(*n).is_none() || n.child_by_field_name("doc").is_some())
        .last()
        .unwrap_or(parent_item);
    let start_byte = first.start_byte();
    let derived_name = unused_alias_name(parent_item.parent()?, ty, ctx.src());
    let type_definition = ty.utf8_text(ctx.src());
    let prefix = ctx.src()[..start_byte].rsplit(['\r', '\n']).next().unwrap();
    let indentation = if prefix.trim().is_empty() { prefix } else { "" };
    let newline = match ctx.src().find(['\r', '\n']).map(|i| &ctx.src()[i..]) {
        Some(s) if s.starts_with("\r\n") => "\r\n",
        Some(s) if s.starts_with('\r') => "\r",
        _ => "\n",
    };

    let mut builder = TextEdit::builder();
    builder.insert(
        start_byte,
        format!("type {derived_name} = {type_definition};{newline}{indentation}"),
    );
    builder.replace(ty.syntax().byte_range(), derived_name);

    Some(Action::refactor("Extract Type Alias").modify(ctx.path(), builder.finish()))
}

fn unused_alias_name(body: tree_sitter::Node<'_>, ty: ast::Ty<'_>, src: &str) -> String {
    // Include imports and references so introducing the alias cannot shadow
    // an existing binding, including one spelled with a percent escape.
    let used: std::collections::HashSet<_> = wit_compiler::traverse::tokens(body)
        .filter_map(ast::Id::cast)
        .map(|id| id.utf8_text(src).trim_start_matches('%'))
        .collect();
    let base = type_alias_name(ty, src);
    let mut name = base.clone();
    for suffix in 2.. {
        if !used.contains(name.as_str()) {
            break;
        }
        name = format!("{base}-v{suffix}");
    }
    name
}

fn type_alias_name(ty: ast::Ty<'_>, src: &str) -> String {
    let mut text = String::new();

    let pieces = wit_compiler::traverse::tokens(ty.syntax())
        .filter(|n| !n.is_error())
        .map(|n| n.utf8_text(src.as_bytes()).unwrap())
        .flat_map(|piece| piece.split(|c: char| !c.is_alphanumeric()))
        .filter(|piece| !piece.is_empty());

    for piece in pieces {
        if !text.is_empty() && !text.ends_with('-') {
            text.push('-');
        }

        // The size in list<T, N> cannot start a WIT identifier component.
        if piece.starts_with(|c: char| c.is_ascii_digit()) {
            text.push_str("size");
        }
        text.push_str(piece);
    }

    text.replace("--", "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_names_ignore_comments_inside_types() {
        for comment in ["/* 123 */", "// 123\n", "/** 123 */", "/// 123\n"] {
            let src = format!("interface i {{ type a = list<{comment}list<u32>>; }}");
            let tree = wit_compiler::Tree::parse(&src);
            assert!(!tree.root_node().has_error(), "{src}");
            let ty = tree.iter().find_map(ast::Ty::cast).unwrap();
            assert_eq!(type_alias_name(ty, &src), "list-list-u32", "{comment}");
        }
    }

    code_action_test! {
        name: sized_list_after_commented_gate,
        code_action: extract_type_alias_action,
        before: {
            "file.wit": r#"
                interface x {
                    @since(version = 1.0.0) /* explanation */ f: func(x: list< /* HERE */ list<u8, 4>>);
                }
            "#,
        },
        after: {
            "file.wit": r#"
                interface x {
                    type list-list-u8-size4 = list< /* HERE */ list<u8, 4>>;
                    @since(version = 1.0.0) /* explanation */ f: func(x: list-list-u8-size4);
                }
            "#,
        },
    }

    code_action_test! {
        name: preserve_function_docs_and_gate,
        code_action: extract_type_alias_action,
        before: {
            "file.wit": r#"
                interface x {
                    /// Function documentation
                    /// with another line.
                    @since(version = 1.0.0)
                    f: func(x: list< /* HERE */ list<u32>>);
                }
            "#,
        },
        after: {
            "file.wit": r#"
                interface x {
                    type list-list-u32 = list< /* HERE */ list<u32>>;
                    /// Function documentation
                    /// with another line.
                    @since(version = 1.0.0)
                    f: func(x: list-list-u32);
                }
            "#,
        },
    }

    code_action_test! {
        name: function_arg_in_interface,
        code_action: extract_type_alias_action,
        before: {
            "file.wit": r#"
                interface x {
                    y: func(a: list< /* HERE */ list<u32>>);
                }
            "#,
        },
        after: {
            "file.wit": r#"
                interface x {
                    type list-list-u32 = list< /* HERE */ list<u32>>;
                    y: func(a: list-list-u32);
                }
            "#,
        },
    }

    code_action_test! {
        name: type_alias_in_world,
        code_action: extract_type_alias_action,
        before: {
            "file.wit": r#"
                world w {
                    type super-complicated = option<list< /* HERE */ list<u32>>>;
                }
            "#,
        },
        after: {
            "file.wit": r#"
                world w {
                    type list-list-u32 = list< /* HERE */ list<u32>>;
                    type super-complicated = option<list-list-u32>;
                }
            "#,
        },
    }
}
