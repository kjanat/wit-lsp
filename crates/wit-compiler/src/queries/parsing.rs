use std::{cell::OnceCell, ops::Range, sync::Mutex};

use crate::{
    Db, Text, Tree,
    access::{NodeKind, Pointer},
    ast::{self, AstNode, ResourceMethod},
    diagnostics::{Diagnostics, Location, SyntaxError, UnsupportedNestedPackage},
    queries::{LineNumbers, SourceFile, calculate_line_numbers},
};

// Key this hint by file identity only. Salsa invalidates parse() whenever
// contents change, but this slot survives across revisions and snapshots.
#[salsa::tracked(return_ref, no_eq)]
pub(crate) fn parse_cache(_db: &dyn Db, _file: SourceFile) -> Mutex<Option<(Text, Tree)>> {
    Mutex::default()
}

/// A private copy of the buffer and its raw tree. Dropping an invalid batch
/// leaves both the stored text and the incremental parse cache untouched.
pub struct SourceEdit<'db> {
    db: &'db mut dyn Db,
    lines: OnceCell<LineNumbers>,
    file: SourceFile,
    text: String,
    tree: Option<Tree>,
}

impl SourceFile {
    /// Hold exclusive write access until the batch commits or is dropped.
    ///
    /// ```compile_fail,E0499
    /// use wit_compiler::{Db, queries::SourceFile};
    /// fn overlapping(file: SourceFile, db: &mut dyn Db) {
    ///     let first = file.edit(db);
    ///     let second = file.edit(db);
    ///     first.commit();
    ///     second.commit();
    /// }
    /// ```
    pub fn edit(self, db: &mut dyn Db) -> SourceEdit<'_> {
        let src = self.contents(db);
        let previous = parse_cache(db, self).lock().unwrap().clone();
        let tree = previous.map(|(old, mut tree)| {
            // A save or disk update may have replaced the text since the last query.
            if old != *src {
                tree.edit_to(&old, src);
            }
            tree
        });
        SourceEdit {
            file: self,
            text: src.to_string(),
            lines: OnceCell::from(calculate_line_numbers(db, self)),
            db,
            tree,
        }
    }
}

impl SourceEdit<'_> {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn line_numbers(&self) -> &LineNumbers {
        self.lines.get_or_init(|| LineNumbers::for_str(&self.text))
    }

    /// Byte offsets refer to the current buffer after all preceding edits.
    /// Both parser points come from that same buffer.
    pub fn replace_range(&mut self, range: Range<usize>, replacement: &str) {
        let old = &self.text[range.clone()];
        let reindex = old.len() != replacement.len()
            || old.contains(['\n', '\r'])
            || replacement.contains(['\n', '\r']);
        if let Some(tree) = &mut self.tree {
            let lines = self.lines.get_or_init(|| LineNumbers::for_str(&self.text));
            let edit = tree_sitter::Range {
                start_byte: range.start,
                end_byte: range.end,
                start_point: lines.point(range.start).unwrap(),
                end_point: lines.point(range.end).unwrap(),
            };
            tree.edit_range(edit, replacement);
        }
        self.text.replace_range(range, replacement);
        if reindex {
            self.lines.take();
        }
    }

    pub fn replace_all(&mut self, text: String) {
        if let Some(tree) = &mut self.tree
            && self.text != text
        {
            tree.edit_to(&self.text, &text);
        }
        self.text = text;
        self.lines.take();
    }

    pub fn commit(self) {
        let db = self.db;
        let text = Text::from(self.text);
        self.file.set_contents(db).to(text.clone());
        // Publish the edited hint after the Salsa write, without holding the
        // cache lock across a revision change. The next parse remains lazy.
        if let Some(tree) = self.tree {
            *parse_cache(db, self.file).lock().unwrap() = Some((text, tree));
        }
    }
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

    if let Some(source) = ast::SourceFile::cast(root) {
        for header in source
            .iter_statements()
            .filter_map(|s| s.nested_package_definition())
            .filter_map(|pkg| pkg.iter_decl_heads().next())
        {
            let diag = UnsupportedNestedPackage {
                location: Location::new(file.path(db), header.range()),
            };
            Diagnostics::push(db, diag.into());
        }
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
        if constructor_result_type(list).is_some() {
            continue;
        }
        let diag = SyntaxError {
            location: Location::new(file.path(db), list.range()),
            rule: Some("constructor result".into()),
        };
        Diagnostics::push(db, diag.into());
    }
}

pub(super) fn constructor_result_type(list: ast::ResultList<'_>) -> Option<ast::Ty<'_>> {
    list.iter_tys().next().filter(|ty| {
        ty.id_opt().is_some() || ty.result_opt().is_some_and(|r| r.payloads().0.is_some())
    })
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
    fn distant_edits_reuse_intervening_records_even_across_notifications() {
        fn replace(batch: &mut SourceEdit<'_>, needle: &str, replacement: &str) {
            let start = batch.text().find(needle).unwrap();
            batch.replace_range(start..start + needle.len(), replacement);
        }

        let src = "interface i { record first { x: u32 } record middle { y: string } record last { z: bool } }";
        for separate_batches in [false, true] {
            let mut db = Compiler::default();
            let path = FilePath::new(&db, "edits.wit".into());
            let file = SourceFile::new(&db, path, src.into());
            let before = parse(&db, file).tree(&db).clone();
            let mut batch = file.edit(&mut db);
            replace(&mut batch, "u32", "list<u32>\r\n");
            if separate_batches {
                batch.commit();
                batch = file.edit(&mut db);
            }
            replace(&mut batch, "bool", "u8");
            batch.commit();

            let after = parse(&db, file).tree(&db);
            let expected = src.replace("u32", "list<u32>\r\n").replace("bool", "u8");
            assert_eq!(file.contents(&db), &expected);
            assert_eq!(after, &Tree::parse(&expected));
            let middle = |tree: &Tree| {
                tree.iter()
                    .filter(|n| n.kind() == "record_item")
                    .nth(1)
                    .unwrap()
                    .id()
            };
            assert_eq!(
                middle(&before),
                middle(after),
                "separate batches: {separate_batches}"
            );
        }
    }

    #[test]
    fn incremental_error_recovery_matches_fresh_flags_and_diagnostics() {
        let mut db = Compiler::default();
        let path = FilePath::new(&db, "mixed.wit".into());
        let file = SourceFile::new(&db, path, "interface i { type t = list<u32>; }".into());
        parse(&db, file);
        for (old, new) in [
            ("list<u32>", "list<u32"),
            ("type t", "\r\n/* 😀 */ type t"),
            ("u32;", "u32>;"),
            ("list<u32>", "???"),
            ("???", "string"),
        ] {
            let mut batch = file.edit(&mut db);
            let start = batch.text().find(old).unwrap();
            batch.replace_range(start..start + old.len(), new);
            batch.commit();
            let fresh = SourceFile::new(&db, path, file.contents(&db).clone());
            assert_eq!(parse(&db, file).tree(&db), parse(&db, fresh).tree(&db));
            assert_eq!(
                parse::accumulated::<Diagnostics>(&db, file),
                parse::accumulated::<Diagnostics>(&db, fresh)
            );
        }
    }

    #[test]
    fn removed_files_release_incremental_parse_hints() {
        let mut db = Compiler::default();
        let ws = crate::queries::Workspace::new(&db, im::OrdMap::new());
        for i in 0..32 {
            let path = format!("untitled:{i}.wit");
            ws.update(&mut db, &path, "interface i {}");
            let file = ws.lookup_by_path(&db, &path).unwrap();
            parse(&db, file);
            assert!(parse_cache(&db, file).lock().unwrap().is_some());
            ws.remove(&mut db, &path);
            assert!(parse_cache(&db, file).lock().unwrap().is_none());
        }
    }

    #[test]
    fn ranged_edits_follow_unparsed_full_replacements() {
        let mut db = Compiler::default();
        let path = FilePath::new(&db, "mixed.wit".into());
        let file = SourceFile::new(&db, path, "interface i { type t = u32; }".into());
        parse(&db, file);
        file.set_contents(&mut db)
            .to("// saved\r\ninterface i { type t = u32; }".into());
        let mut batch = file.edit(&mut db);
        batch.replace_all("// saved\r\ninterface i { type t = list<u32>; }".into());
        let range = Tree::parse(batch.text())
            .iter()
            .find(|n| n.kind() == "u32")
            .unwrap()
            .range();
        batch.replace_range(range.start_byte..range.end_byte, "string");
        batch.commit();
        let expected = "// saved\r\ninterface i { type t = list<string>; }";
        assert_eq!(file.contents(&db), expected);
        assert_eq!(parse(&db, file).tree(&db), &Tree::parse(expected));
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
    fn nested_package_reports_unsupported_header_instead_of_silently_skipping_its_body() {
        let db = Compiler::default();
        let path = FilePath::new(&db, "nested.wit".into());
        let src = "package a:b { interface i { type t = missing; } }";
        let file = SourceFile::new(&db, path, src.into());
        let ws = crate::queries::Workspace::new(&db, im::OrdMap::unit(path, file));
        let diagnostics = crate::diagnostics::check_all(&db, ws);
        let [Diagnostic::UnsupportedNestedPackage(error)] = diagnostics.as_slice() else {
            panic!("{diagnostics:?}");
        };
        let range = error.location.range;
        assert_eq!(&src[range.start_byte..range.end_byte], "package a:b");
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
