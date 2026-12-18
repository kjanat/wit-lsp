use std::fmt::Display;

use tree_sitter::{InputEdit, Node, Parser, Point, Range};

use crate::{Text, ast::AstNode, traverse::Order};

/// A wrapper around [`tree_sitter::Tree`] that is comparable.
#[derive(Debug, Clone)]
pub struct Tree(pub tree_sitter::Tree);

/// Infer a replacement only when a caller supplied full text without a range.
fn input_edit(old: &str, new: &str) -> InputEdit {
    let common = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let start_byte = old.floor_char_boundary(common);
    let suffix = old[start_byte..]
        .bytes()
        .rev()
        .zip(new[start_byte..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let old_end_byte = old.ceil_char_boundary(old.len() - suffix);
    let new_end_byte = new.len() - (old.len() - old_end_byte);
    let start_position = advance(Point::new(0, 0), &old[..start_byte]);

    InputEdit {
        start_byte,
        old_end_byte,
        new_end_byte,
        start_position,
        old_end_position: advance(start_position, &old[start_byte..old_end_byte]),
        new_end_position: advance(start_position, &new[start_byte..new_end_byte]),
    }
}

// Tree-sitter columns count UTF-8 bytes since the last LF, including any CR.
fn advance(mut point: Point, text: &str) -> Point {
    for byte in text.bytes() {
        if byte == b'\n' {
            point.row += 1;
            point.column = 0;
        } else {
            point.column += 1;
        }
    }
    point
}

impl Tree {
    pub fn parse(src: &str) -> Tree {
        Self::parse_incremental(&src.into(), &mut None)
    }

    pub(crate) fn edit_range(&mut self, range: Range, replacement: &str) {
        self.0.edit(&InputEdit {
            start_byte: range.start_byte,
            old_end_byte: range.end_byte,
            new_end_byte: range.start_byte + replacement.len(),
            start_position: range.start_point,
            old_end_position: range.end_point,
            new_end_position: advance(range.start_point, replacement),
        });
    }

    pub(crate) fn edit_to(&mut self, old: &str, new: &str) {
        self.0.edit(&input_edit(old, new));
    }

    pub(crate) fn parse_incremental(src: &Text, previous: &mut Option<(Text, Tree)>) -> Tree {
        let mut parser = Parser::new();
        let lang = tree_sitter_wit::LANGUAGE.into();
        parser
            .set_language(&lang)
            .expect("The tree-sitter dependencies should be in sync");

        let old_tree = previous.as_mut().map(|(old, tree)| {
            if old != src {
                tree.edit_to(old, src);
            }
            &tree.0
        });
        let tree = Tree(
            parser
                .parse(src.as_str(), old_tree)
                .expect("We don't use cancellation"),
        );
        // Only reuse the tree parsed from the real source. The compatibility
        // pass below may return a tree containing synthetic tokens.
        *previous = Some((src.clone(), tree.clone()));
        if tree.root_node().has_error()
            && (src.contains("record") || src.contains("own"))
            && let Some(recovered) = tree.recover_legacy_syntax(src, &mut parser)
        {
            return recovered;
        }
        tree
    }

    /// The upstream grammar requires a record field and only recognizes
    /// explicit handles spelled `borrow<T>`. Retry these two forms on parse
    /// errors so existing files keep their declarations and reference spans.
    fn recover_legacy_syntax(&self, src: &str, parser: &mut Parser) -> Option<Tree> {
        // A comment is extra, but its children are ordinary tokens. Skip its
        // entire span while retaining tokens inside Tree-sitter ERROR nodes.
        let mut comment_end = 0;
        let tokens: Vec<_> = self
            .iter()
            .filter(|n| {
                if crate::ast::Comment::cast(*n).is_some() {
                    comment_end = n.end_byte();
                }
                n.start_byte() >= comment_end
                    && n.child_count() == 0
                    && !n.is_missing()
                    && !n.is_extra()
            })
            .collect();
        let mut input = String::new();
        let mut edits = Vec::new();
        let mut offset = 0;
        for i in 0..tokens.len() {
            let (start, end, position, replacement) = match &tokens[i..] {
                // A zero-width field after remapping is ignored by metadata.
                [record, name, open, close, ..]
                    if (record.kind(), name.kind(), open.kind(), close.kind())
                        == ("record", "id", "{", "}") =>
                {
                    (
                        close.start_byte(),
                        close.start_byte(),
                        close.start_position(),
                        "x:t",
                    )
                }
                // During recovery the parser can split a comment inside the
                // brackets into error tokens. Let the handle grammar validate
                // the payload and closing bracket on the second pass.
                [own, open, ..]
                    if own.kind() == "id"
                        && &src[own.byte_range()] == "own"
                        && open.kind() == "<" =>
                {
                    (
                        own.start_byte(),
                        own.end_byte(),
                        own.start_position(),
                        "borrow",
                    )
                }
                _ => continue,
            };
            input.push_str(&src[offset..start]);
            input.push_str(replacement);
            offset = end;
            // Apply the inverse edits left-to-right, in original coordinates.
            edits.push(InputEdit {
                start_byte: start,
                old_end_byte: start + replacement.len(),
                new_end_byte: end,
                start_position: position,
                old_end_position: Point::new(position.row, position.column + replacement.len()),
                new_end_position: Point::new(position.row, position.column + end - start),
            });
        }
        if edits.is_empty() {
            return None;
        }
        input.push_str(&src[offset..]);
        let mut tree = parser.parse(input, None)?;
        for edit in edits {
            tree.edit(&edit);
        }
        Some(Tree(tree))
    }

    pub fn node_at(&self, point: Point) -> Option<Node<'_>> {
        self.ancestors(point).next()
    }

    /// Finds the node at a particular location, returning the node, followed by
    /// all parent nodes.
    #[track_caller]
    pub fn ancestors(&self, point: Point) -> impl DoubleEndedIterator<Item = Node<'_>> {
        let root = self.root_node();

        assert!(
            point <= root.end_position(),
            "{point} must lie within {:?}",
            root.range()
        );

        let mut nodes = vec![root];

        let mut cursor = root.walk();

        loop {
            if cursor.goto_first_child_for_point(point).is_none() && !cursor.goto_last_child() {
                break;
            }

            // Tree-sitter skips children ending at the cursor. Keep selecting
            // the preceding token at its end, including before whitespace.
            let child = cursor.node();
            if child.start_position() >= point
                && child
                    .prev_sibling()
                    .is_some_and(|previous| previous.end_position() == point)
            {
                cursor.goto_previous_sibling();
            }

            let child = cursor.node();
            if point < child.start_position() || point > child.end_position() {
                break;
            }
            nodes.push(child);
        }

        nodes.into_iter().rev()
    }

    /// Iterate over all nodes in the tree, depth first.
    pub fn iter(&self) -> impl Iterator<Item = Node<'_>> {
        crate::traverse::tree(&self.0, Order::Pre)
    }

    pub fn find<'tree, N>(&'tree self, range: Range) -> N
    where
        N: AstNode<'tree>,
    {
        let mut cursor = self.walk();

        loop {
            let index = cursor.goto_first_child_for_point(range.start_point);
            if index.is_none() {
                break;
            }
            // Nested inline interfaces share the same body kind as the world.
            if cursor.node().range() == range
                && let Some(strongly_typed) = N::cast(cursor.node())
            {
                return strongly_typed;
            }
        }

        panic!(
            "Unable to find a {} node at {}..{}",
            N::NAME,
            range.start_point,
            range.end_point
        )
    }
}

impl Display for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.root_node())
    }
}

impl From<tree_sitter::Tree> for Tree {
    fn from(value: tree_sitter::Tree) -> Self {
        Tree(value)
    }
}

impl From<Tree> for tree_sitter::Tree {
    fn from(value: Tree) -> Self {
        value.0
    }
}

impl std::ops::Deref for Tree {
    type Target = tree_sitter::Tree;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl PartialEq for Tree {
    fn eq(&self, other: &Self) -> bool {
        if *self.language() != *other.language() {
            // They use different languages
            return false;
        }

        if self.included_ranges() != other.included_ranges() {
            // The trees spans different ranges
            return false;
        }

        // Looks like we need to walk the tree
        let mut left = crate::traverse::tree(&self.0, Order::Pre);
        let mut right = crate::traverse::tree(other, Order::Pre);

        loop {
            match (left.next(), right.next()) {
                (Some(lhs), Some(rhs)) => {
                    if lhs.range() != rhs.range() || lhs.kind_id() != rhs.kind_id() {
                        return false;
                    }
                }
                (None, Some(_)) | (Some(_), None) => return false,
                (None, None) => return true,
            }
        }
    }
}

impl Eq for Tree {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Handle, HasSource, RecordItem};

    #[test]
    fn incremental_edits_match_fresh_trees_and_source_ranges() {
        let mut previous = None;
        for src in [
            "",
            "interface i { /* é😀 */ resource r { constructor(); } }",
            "interface i { /* ê😀 */ resource r { constructor(); } }",
            "interface i { /* ê😁 */ resource r { constructor(); } }",
            "interface i { /* ê😁 */ resource r { constructor() -> result<r, string; } }",
            "interface i { /* ê😁 */ resource r { constructor() -> result<r, string>; } }",
            "interface i {\r\n record f {}\r\n resource r; get: func() -> own<r>;\r\n}",
            "interface i {\r\n record f { v: u32 }\r\n resource r; get: func() -> own<r>;\r\n}",
            "interface i {\r\n record f { v: u32 }\r\n resource r; get: func() -> borrow<r>;\r\n}",
            "interface i {}",
            "",
        ] {
            let actual = Tree::parse_incremental(&src.into(), &mut previous);
            let expected = Tree::parse(src);
            assert_eq!(actual, expected, "{src}");
            assert_eq!(
                actual.root_node().to_sexp(),
                expected.root_node().to_sexp(),
                "{src}"
            );
        }
    }

    #[test]
    fn legacy_recovery_ignores_comments_between_tokens() {
        for src in [
            "interface i { record r { /* no fields */ } }",
            "interface i { record r { // no fields\n } }",
            "interface i { resource r; type a = own</* resource */r>; }",
            "interface i { resource r; type a = own /* handle */ <// resource\n r>; }",
        ] {
            let tree = Tree::parse(src);
            assert!(!tree.root_node().has_error(), "{src}: {tree}");
            assert_eq!(tree.root_node().end_byte(), src.len());
            assert!(tree.iter().any(|n| crate::ast::Comment::cast(n).is_some()));
            if src.contains("own") {
                let handle = tree.iter().find_map(Handle::cast).unwrap();
                assert_eq!(handle.id().unwrap().utf8_text(src), "r");
                assert!(handle.utf8_text(src).starts_with("own"));
            }
        }
        let invalid = Tree::parse("interface i { type a = own</* missing resource */>; }");
        assert!(invalid.root_node().has_error());
    }

    #[test]
    fn legacy_recovery_preserves_original_ranges() {
        let src = "interface i { /* é😀 */ record r {} resource f; get: func(x: own<f>) -> own<f>;\r\nrecord next { field: u32 } }";
        let tree = Tree::parse(src);
        assert!(!tree.root_node().has_error(), "{tree}");
        assert_eq!(tree.root_node().end_byte(), src.len());
        let records: Vec<_> = tree
            .iter()
            .filter_map(RecordItem::cast)
            .map(|r| r.utf8_text(src))
            .collect();
        assert_eq!(records, ["record r {}", "record next { field: u32 }"]);
        let handles: Vec<_> = tree.iter().filter_map(Handle::cast).collect();
        assert_eq!(handles.len(), 2);
        for handle in handles {
            assert_eq!(handle.utf8_text(src), "own<f>");
            let name = handle.id().unwrap();
            assert_eq!(name.utf8_text(src), "f");
            assert_eq!(name.range().start_point.column, name.range().start_byte);
        }
        let invalid = Tree::parse("interface i { record r {} type t = ???; }");
        assert!(invalid.root_node().has_error());
    }
}
