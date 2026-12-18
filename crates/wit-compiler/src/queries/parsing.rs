use std::sync::Mutex;

use crate::{
    Db, Text, Tree,
    access::{NodeKind, Pointer},
    ast::{AstNode, ResourceMethod},
    diagnostics::{Diagnostics, Location, SyntaxError},
    queries::SourceFile,
};

// Key this hint by file identity only. Salsa invalidates parse() whenever
// contents change, but this slot survives across revisions and snapshots.
#[salsa::tracked(return_ref, no_eq)]
pub(crate) fn parse_cache(_db: &dyn Db, _file: SourceFile) -> Mutex<Option<(Text, Tree)>> {
    Mutex::default()
}

/// Parse a [`SourceFile`] into an [`Ast`], emitting any [`SyntaxError`]s as
/// they occur.
#[salsa::tracked]
#[allow(clippy::clone_on_copy)]
#[tracing::instrument(level = "debug", skip_all, fields(file = %file.path(db).raw_path(db)))]
pub fn parse(db: &dyn Db, file: SourceFile) -> Ast {
    let src = file.contents(db);
    let mut previous = parse_cache(db, file).lock().unwrap();
    let tree = Tree::parse_incremental(src, &mut previous);
    drop(previous);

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
// A name may refer to a result declared later. Lowering checks its target.
fn check_constructor_results(db: &dyn Db, tree: &Tree, file: SourceFile) {
    for method in tree
        .iter()
        .filter_map(ResourceMethod::cast)
        .filter(|m| m.is_constructor())
    {
        let Some(list) = method.iter_result_lists().next() else {
            continue;
        };
        if has_syntax_error(list.syntax()) {
            // The general syntax diagnostic already covers this list.
            continue;
        }
        if list.iter_tys().next().is_some_and(|ty| {
            ty.id_opt().is_some() || ty.result_opt().is_some_and(|r| r.payloads().0.is_some())
        }) {
            continue;
        }
        let diag = SyntaxError {
            location: Location::new(file.path(db), list.range()),
            rule: Some("constructor result".into()),
        };
        Diagnostics::push(db, diag.into());
    }
}

pub(super) fn has_syntax_error(node: tree_sitter::Node<'_>) -> bool {
    node.has_error()
        && crate::traverse::cursor(node.walk(), crate::traverse::Order::Pre).any(is_syntax_error)
}

fn is_syntax_error(node: tree_sitter::Node<'_>) -> bool {
    if !node.is_missing() {
        return node.is_error();
    }
    // Upstream expects at least one entry in these lists. Preserve the
    // empty forms supported by the compiler, including tuple<>.
    let Some(parent) = node.parent() else {
        return true;
    };
    let body = match (node.kind(), parent.kind()) {
        ("id", "ty")
            if parent
                .parent()
                .is_some_and(|p| p.kind() == "tuple_list" && p.byte_range().is_empty()) =>
        {
            return false;
        }
        ("id", "variant_case") => parent.parent(),
        ("enum_case" | "flags_field", "body") => Some(parent),
        _ => return true,
    };
    body.is_none_or(|body| {
        body.children(&mut body.walk()).any(|child| {
            !child.is_extra()
                && !child.byte_range().is_empty()
                && !matches!(child.kind(), "{" | "}")
        })
    })
}

fn emit_syntax_errors(db: &dyn Db, tree: &Tree, file: SourceFile) {
    for error_node in tree.iter().filter(|node| is_syntax_error(*node)) {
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
            let rule = if error_node.is_missing() {
                Some(error_node.kind().to_string())
            } else if parent.is_error() {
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
    fn workspace_edits_reuse_unchanged_subtrees_across_snapshots() {
        use crate::queries::Workspace;
        use salsa::ParallelDatabase;

        let mut db = Compiler::default();
        let path = FilePath::new(&db, "edits.wit".into());
        let src = "interface i { record first { x: u32 } record second { y: string } }";
        let file = SourceFile::new(&db, path, src.into());
        let ws = Workspace::new(&db, im::OrdMap::unit(path, file));
        let before = {
            let snap = db.snapshot();
            parse(&*snap, file).tree(&*snap).clone()
        };
        // No intervening parse. The next request must cover both edits.
        ws.update(&mut db, "edits.wit", src.replace("u32", "u64"));
        let changed = src.replace("u32", "list<string>\r\n");
        ws.update(&mut db, "edits.wit", &changed);
        let snap = db.snapshot();
        let after = parse(&*snap, file).tree(&*snap);
        assert_eq!(after, &Tree::parse(&changed));
        assert_eq!(before, Tree::parse(src));
        let second = |tree: &Tree| {
            tree.iter()
                .filter(|n| n.kind() == "record_item")
                .nth(1)
                .unwrap()
                .id()
        };
        assert_eq!(
            second(&before),
            second(after),
            "Tree-sitter should reuse the second record"
        );
    }

    #[test]
    fn missing_result_delimiter_reports_one_error_at_the_insertion_point() {
        for src in [
            "interface i { resource r { constructor() -> result<r, string; } }",
            "interface i { f: func() -> result<string, string; }",
        ] {
            let db = Compiler::default();
            let path = FilePath::new(&db, "missing.wit".into());
            let file = SourceFile::new(&db, path, src.into());
            let diagnostics = parse::accumulated::<Diagnostics>(&db, file);
            let [Diagnostic::SyntaxError(error)] = diagnostics.as_slice() else {
                panic!("{src}: {diagnostics:?}");
            };
            let offset = src.find(';').unwrap();
            assert_eq!(error.location.range.start_byte, offset);
            assert_eq!(error.location.range.end_byte, offset);
            assert_eq!(error.rule.as_deref(), Some(">"));

            let fixed = SourceFile::new(&db, path, src.replace(';', ">;").into());
            assert!(parse::accumulated::<Diagnostics>(&db, fixed).is_empty());
        }
    }

    #[test]
    fn missing_package_semicolon_is_reported() {
        let db = Compiler::default();
        let file = SourceFile::new(
            &db,
            FilePath::new(&db, "package.wit".into()),
            "package example:demo".into(),
        );
        let diagnostics = parse::accumulated::<Diagnostics>(&db, file);
        let [Diagnostic::SyntaxError(error)] = diagnostics.as_slice() else {
            panic!("{diagnostics:?}");
        };
        assert_eq!(error.rule.as_deref(), Some(";"));
    }

    #[test]
    fn invalid_constructor_results_report_one_syntax_error() {
        for ty in [
            "string",
            "tuple<>",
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
