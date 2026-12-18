use crate::Text;

use tree_sitter::{Node, Range};

pub trait AstNode<'tree>: 'tree {
    const NAME: &'static str;

    fn cast(node: Node<'tree>) -> Option<Self>
    where
        Self: Sized;

    fn syntax(&self) -> Node<'tree>;

    fn range(&self) -> Range {
        self.syntax().range()
    }
}

pub trait HasSource {
    /// Given the contents of a file, extract the text that corresponds to this
    /// [`AstNode`].
    fn utf8_text(self, file_contents: &str) -> &str;
}

impl<'tree, A> HasSource for A
where
    A: AstNode<'tree>,
{
    fn utf8_text(self, file_contents: &str) -> &str {
        self.syntax()
            .utf8_text(file_contents.as_bytes())
            .expect("unreachable")
    }
}

pub trait HasIdent {
    fn identifier(self, src: &str) -> Option<&str>;
}

impl<A> HasIdent for &A
where
    A: HasIdent + Clone,
{
    fn identifier(self, src: &str) -> Option<&str> {
        self.clone().identifier(src)
    }
}

pub trait HasAttr<'tree>: AstNode<'tree> {
    fn docs(&self, src: &str) -> Option<Text> {
        crate::documentation(self.syntax(), src)
    }
}

impl<'tree, A: AstNode<'tree>> HasAttr<'tree> for A {}

pub trait NodeExt<'tree> {}
