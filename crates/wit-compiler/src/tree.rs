use std::fmt::Display;

use tree_sitter::{InputEdit, Node, Parser, Point, Range};

use crate::{ast::AstNode, traverse::Order};

/// A wrapper around [`tree_sitter::Tree`] that is comparable.
#[derive(Debug, Clone)]
pub struct Tree(pub tree_sitter::Tree);

impl Tree {
    pub fn parse(src: &str) -> Tree {
        let mut parser = Parser::new();
        let lang = tree_sitter_wit::LANGUAGE.into();
        parser
            .set_language(&lang)
            .expect("The tree-sitter dependencies should be in sync");

        // TODO: Use incremental parsing if we've already parsed this file before
        let tree = Tree(parser.parse(src, None).expect("We don't use cancellation"));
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
        let tokens: Vec<_> = self
            .iter()
            .filter(|n| n.child_count() == 0 && !n.is_missing() && !n.is_extra())
            .collect();
        let mut input = String::new();
        let mut edits = Vec::new();
        let mut offset = 0;
        for [first, second, third, last] in tokens.array_windows() {
            let (start, end, position, replacement) =
                match (first.kind(), second.kind(), third.kind(), last.kind()) {
                    // A zero-width field after remapping is ignored by metadata.
                    ("record", "id", "{", "}") => (
                        last.start_byte(),
                        last.start_byte(),
                        last.start_position(),
                        "x:t",
                    ),
                    ("id", "<", "id", ">") if &src[first.byte_range()] == "own" => (
                        first.start_byte(),
                        first.end_byte(),
                        first.start_position(),
                        "borrow",
                    ),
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
