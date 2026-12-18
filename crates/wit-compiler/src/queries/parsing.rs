use crate::{
    Db, Text, Tree,
    access::{NodeKind, Pointer},
    ast::{AstNode, ResourceMethod},
    diagnostics::{Diagnostics, Location, SyntaxError},
    queries::SourceFile,
};

/// Parse a [`SourceFile`] into an [`Ast`], emitting any [`SyntaxError`]s as
/// they occur.
#[salsa::tracked]
#[allow(clippy::clone_on_copy)]
#[tracing::instrument(level = "debug", skip_all, fields(file = %file.path(db).raw_path(db)))]
pub fn parse(db: &dyn Db, file: SourceFile) -> Ast {
    let src = file.contents(db);
    let tree = Tree::parse(src);

    let root = tree.root_node();

    if root.has_error() {
        emit_syntax_errors(db, &tree, file);
    }

    if src.contains("constructor") {
        check_constructor_results(db, &tree, file);
    }

    Ast::new(db, tree, src.clone())
}

// The upstream grammar reuses the function result list for constructors.
// Only a single result with a success payload is legal here.
fn check_constructor_results(db: &dyn Db, tree: &Tree, file: SourceFile) {
    for method in tree
        .iter()
        .filter_map(ResourceMethod::cast)
        .filter(|m| m.is_constructor())
    {
        let Some(list) = method.iter_result_lists().next() else {
            continue;
        };
        let result = list.iter_tys().next().and_then(|ty| ty.result_opt());
        if list.syntax().has_error() {
            // ERROR nodes are already reported by emit_syntax_errors. A
            // missing token alone can also make a result list incomplete.
            if crate::traverse::cursor(list.syntax().walk(), crate::traverse::Order::Pre)
                .any(|n| n.is_error())
            {
                continue;
            }
        } else if result.is_some_and(|r| r.payloads().0.is_some()) {
            continue;
        }
        let diag = SyntaxError {
            location: Location::new(file.path(db), list.range()),
            rule: Some("constructor result".into()),
        };
        Diagnostics::push(db, diag.into());
    }
}

fn emit_syntax_errors(db: &dyn Db, tree: &Tree, file: SourceFile) {
    for error_node in tree.iter().filter(|node| node.is_error()) {
        // The upstream include-with production ends at the closing brace,
        // leaving its optional trailing semicolon as a separate error.
        if error_node.child_count() == 1
            && error_node.child(0).is_some_and(|n| n.kind() == ";")
            && error_node.prev_named_sibling().is_some_and(|n| {
                n.kind() == "include_item"
                    && n.child(n.child_count().saturating_sub(1))
                        .is_some_and(|n| n.kind() == "definitions")
            })
        {
            continue;
        }
        if let Some(parent) = error_node.parent() {
            let location = Location::new(file.path(db), error_node.range());
            let rule = if parent.is_error() {
                None
            } else {
                Some(parent.kind().to_string())
            };
            let diag = SyntaxError { location, rule };
            Diagnostics::push(db, diag.into());
        }
    }
}

#[salsa::tracked]
#[derive(Debug, Clone)]
pub struct Ast {
    #[return_ref]
    pub tree: Tree,
    #[return_ref]
    pub src: Text,
}

impl Ast {
    pub fn root_node(self, db: &dyn Db) -> tree_sitter::Node<'_> {
        self.tree(db).root_node()
    }

    pub fn source_file(self, db: &dyn Db) -> crate::ast::SourceFile<'_> {
        let root = self.root_node(db);
        crate::ast::SourceFile::cast(root).expect("The root node is always a source_file")
    }

    pub fn get<K: NodeKind>(self, db: &dyn Db, ptr: Pointer<K>) -> K::Ast<'_> {
        ptr.ast_node(self.tree(db))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Compiler, diagnostics::Diagnostic, queries::FilePath};

    #[test]
    fn invalid_constructor_results_report_one_syntax_error() {
        for ty in [
            "string",
            "result",
            "result<_, string>",
            "result<r, >",
            "(x: string)",
        ] {
            let db = Compiler::default();
            let src = format!("interface i {{ resource r {{ constructor() -> {ty}; }} }}");
            let file = SourceFile::new(&db, FilePath::new(&db, "bad.wit".into()), src.into());
            let diagnostics = parse::accumulated::<Diagnostics>(&db, file);
            assert!(
                matches!(diagnostics.as_slice(), [Diagnostic::SyntaxError(_)]),
                "{ty}: {diagnostics:?}"
            );
        }
    }
}
