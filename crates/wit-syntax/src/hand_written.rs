use std::borrow::Cow;

use crate::{
    AstNode, DeclHead, EnumCase, FlagsField, GateItem, HasIdent, HasSource, Id, PackageDecl,
    PackageItems, ResourceMethod, Result_, SourceFile, Text, Ty, UseNamesItem,
};
use tree_sitter::Node;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Comment<'tree>(Node<'tree>);

impl<'tree> AstNode<'tree> for Comment<'tree> {
    const NAME: &'static str = "comment";

    fn cast(node: Node<'tree>) -> Option<Self> {
        matches!(node.kind(), "line_comment" | "block_comment").then_some(Self(node))
    }

    fn syntax(&self) -> Node<'tree> {
        self.0
    }
}

/// Documentation comments in reverse source order, including those after a gate.
pub fn doc_comments(mut node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    if node.kind() == "func_item"
        && let Some(parent) = node.parent().filter(|n| n.kind() == "resource_method")
    {
        node = parent;
    }
    // Top-level gates are inside the declaration. A doc comment between
    // the gate and the keyword is therefore a child, not a sibling.
    let keyword = matches!(node.kind(), "interface_item" | "world_item")
        .then(|| crate::children(node).find(|n| matches!(n.kind(), "interface" | "world")))
        .flatten();
    let leading =
        std::iter::successors(keyword.and_then(|n| n.prev_sibling()), |n| n.prev_sibling());
    leading
        .chain(std::iter::successors(node.prev_sibling(), |n| {
            n.prev_sibling()
        }))
        .filter(|n| GateItem::cast(*n).is_none() && n.kind() != "external_id")
        .take_while(|n| n.child_by_field_name("doc").is_some())
}

pub fn documentation(node: Node<'_>, src: &str) -> Option<Text> {
    let mut lines: Vec<_> = doc_comments(node)
        .filter_map(|n| n.child_by_field_name("doc"))
        .map(|doc| {
            let text = &src[doc.byte_range()];
            text.strip_prefix(' ').unwrap_or(text).trim_end()
        })
        .collect();
    lines.reverse();
    (!lines.is_empty()).then(|| lines.join("\n").into())
}

impl<'tree> SourceFile<'tree> {
    pub fn decl_opt(self) -> Option<PackageDecl<'tree>> {
        self.iter_statements().find_map(|s| s.package_decl())
    }
    pub fn iter_package_items(self) -> impl Iterator<Item = PackageItems<'tree>> {
        self.iter_statements().filter_map(|s| s.package_items())
    }
}

impl DeclHead<'_> {
    pub fn name_range(self) -> Option<tree_sitter::Range> {
        let mut range = self.range();
        let start = self.iter_ids().next()?.range();
        range.start_byte = start.start_byte;
        range.start_point = start.start_point;
        Some(range)
    }
}

impl<'tree> Id<'tree> {
    /// Upstream aliases the identifier itself for enum and flag members.
    pub fn from_name(node: Node<'tree>) -> Option<Self> {
        matches!(node.kind(), "id" | "enum_case" | "flags_field").then_some(Self(node))
    }
}

impl<'tree> Result_<'tree> {
    /// Upstream leaves the payloads unnamed. For `result<_, E>` the
    /// first (and only) type node is the error payload.
    pub fn payloads(self) -> (Option<Ty<'tree>>, Option<Ty<'tree>>) {
        let mut types = self.iter_tys();
        let omitted_ok = crate::children(self.syntax()).any(|n| n.kind() == "_");
        let ok = if omitted_ok { None } else { types.next() };
        (ok, types.next())
    }
}

impl ResourceMethod<'_> {
    pub fn is_constructor(self) -> bool {
        self.iter_param_lists().next().is_some()
    }
}

impl HasIdent for FlagsField<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        (!self.syntax().is_missing()).then(|| crate::ident(self.utf8_text(src)))
    }
}
impl HasIdent for EnumCase<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        (!self.syntax().is_missing()).then(|| crate::ident(self.utf8_text(src)))
    }
}
impl HasIdent for ResourceMethod<'_> {
    fn identifier(self, src: &str) -> Option<&str> {
        Some(crate::ident(self.name_opt()?.utf8_text(src)))
    }
}

impl<'tree> UseNamesItem<'tree> {
    pub fn name(self) -> Option<Id<'tree>> {
        self.id().or_else(|| self.alias_item()?.path())
    }
    pub fn alias_opt(self) -> Option<Id<'tree>> {
        self.alias_item()?.alias()
    }
}

impl Comment<'_> {
    /// The actual comment text.
    pub fn text(self, src: &str) -> Cow<'_, str> {
        let src = self.utf8_text(src);

        if let Some(stripped) = src.strip_prefix("//") {
            stripped.trim().into()
        } else {
            block_comment(src)
        }
    }
}

fn block_comment(src: &str) -> Cow<'_, str> {
    // Remove the initial /* and final */ from the string
    let content = &src[2..src.len() - 2].trim();

    if !content.contains('\n') {
        return Cow::Borrowed(content);
    }

    // Split the content into lines, stripping the leading and trailing whitespace
    let lines: Vec<&str> = content.lines().map(str::trim).collect();

    // Calculate the smallest number of leading spaces in lines that are not only asterisks
    let min_spaces = lines
        .iter()
        .filter(|&line| !line.trim().is_empty() && !line.trim().chars().all(|c| c == '*'))
        .map(|line| line.chars().take_while(|&c| c == ' ').count())
        .min()
        .unwrap_or(0);

    // Concatenate all lines, removing the calculated leading spaces and leading asterisks
    let mut result = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            result.push('\n');
        }
        let trimmed_line = if line.len() > min_spaces {
            line[min_spaces..].trim_start_matches('*').trim_start()
        } else {
            ""
        };
        result.push_str(trimmed_line);
    }

    Cow::Owned(result)
}

#[cfg(test)]
mod tests {
    use crate::AstNode;

    use super::*;

    fn comment_value(src: &str) -> Cow<'_, str> {
        let mut p = tree_sitter::Parser::new();
        let lang = tree_sitter_wit::LANGUAGE.into();
        p.set_language(&lang).unwrap();
        let tree = p.parse(src, None).unwrap();

        let mut cursor = tree.walk();
        let comment = tree
            .root_node()
            .children(&mut cursor)
            .find_map(Comment::cast)
            .unwrap();

        comment.text(src)
    }

    #[test]
    fn slash_comment() {
        let src = "// word";

        let got = comment_value(src);

        assert_eq!(got, "word");
    }

    #[test]
    fn slash_comment_with_newlines() {
        let src = "// word\n\n";

        let got = comment_value(src);

        assert_eq!(got, "word");
    }

    #[test]
    fn single_line_block_comment() {
        let src = "/* word */";

        let got = comment_value(src);

        assert_eq!(got, "word");
    }

    #[test]
    fn multi_line_block_comment() {
        let src = r#"
        /* this
            is
            a
            comment */
    "#;

        let got = comment_value(src);

        assert_eq!(got, "this\nis\na\ncomment");
    }

    #[test]
    fn multi_line_block_comment_with_asterisks() {
        let src = r#"
        /*
            * this
            * is
            * a
            * comment
            */
    "#;

        let got = comment_value(src);

        assert_eq!(got, "this\nis\na\ncomment");
    }

    #[test]
    #[ignore = "FIXME"]
    fn multi_line_block_comment_with_indentation() {
        let src = r#"
        /*
            this
            is
                an indented
            comment
         */
    "#;

        let got = comment_value(src);

        assert_eq!(got, "this\nis\n     an indented\ncomment");
    }
}
