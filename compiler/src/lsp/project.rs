//! Whole-project analysis for the editor: the project containing a document
//! is checked as `ouro check` would check it, but with the text of open
//! (possibly unsaved) documents in place of the files on disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::analysis::LineIndex;
use crate::diag::{Diagnostic, Severity};
use crate::span::{FileId, SourceMap, Span};
use crate::{Analysis, ProjectSpec};

/// The most files a project walk will collect.
const MAX_FILES: usize = 2000;

/// The path of a `file://` URI, with `%XX` escapes decoded.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&rest[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8(out).ok()?))
}

/// The `file://` URI of `path`, escaping what a URI needs escaped.
pub fn path_to_uri(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The project that contains `file`: the nearest enclosing directory with a
/// `main.ouro` is the root and every `.ouro` file under it is a member;
/// without one, the file and what it imports.
pub fn spec_for(file: &Path) -> ProjectSpec {
    let root = file
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .find(|d| d.join("main.ouro").is_file());
    let Some(root) = root else {
        return ProjectSpec::of_file(file);
    };
    let mut files = Vec::new();
    collect(root, &mut files);
    if !files.iter().any(|f| f == file) {
        files.push(file.to_path_buf());
    }
    ProjectSpec::of_dir(root, files)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        if out.len() >= MAX_FILES {
            return;
        }
        let hidden = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if hidden {
            continue;
        }
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "ouro") {
            out.push(path);
        }
    }
}

/// A checked project, with the files that were loaded.
pub struct Checked {
    pub map: SourceMap,
    pub analysis: Analysis,
    /// The URI to report for each loaded file (open documents keep the URI
    /// the editor used).
    pub uris: HashMap<FileId, String>,
}

impl Checked {
    /// The file of `uri` in the project, if it was loaded.
    pub fn file_of(&self, uri: &str) -> Option<FileId> {
        self.uris.iter().find(|(_, u)| *u == uri).map(|(f, _)| *f)
    }
}

/// Analyze the project containing the document `uri`, reading open
/// documents from `docs` and everything else from disk. `None` when `uri`
/// is not a file.
pub fn check(docs: &HashMap<String, String>, uri: &str) -> Option<Checked> {
    let path = uri_to_path(uri)?;
    let spec = spec_for(&path);
    let open: HashMap<PathBuf, (&String, &String)> = docs
        .iter()
        .filter_map(|(u, t)| Some((uri_to_path(u)?, (u, t))))
        .collect();
    let read = |p: &Path| match open.get(p) {
        Some((_, text)) => Ok((*text).clone()),
        None => std::fs::read_to_string(p).map_err(|e| e.to_string()),
    };
    let mut map = SourceMap::new();
    let a = crate::analyze_project(&mut map, &spec, &read);
    let mut uris = HashMap::new();
    for i in 0..map.len() {
        let id = FileId(i as u32);
        let p = PathBuf::from(&map.file(id).path);
        let u = open
            .get(&p)
            .map_or_else(|| path_to_uri(&p), |(u, _)| (*u).clone());
        uris.insert(id, u);
    }
    Some(Checked {
        map,
        analysis: a.into_analysis(),
        uris,
    })
}

impl Checked {
    /// LSP diagnostics of every loaded file, by URI. Files without
    /// diagnostics are present with an empty list.
    pub fn diagnostics(&self) -> HashMap<String, Vec<Value>> {
        let mut out: HashMap<String, Vec<Value>> = self
            .uris
            .values()
            .map(|u| (u.clone(), Vec::new()))
            .collect();
        let indexes: HashMap<FileId, LineIndex> = self
            .uris
            .keys()
            .map(|&f| (f, LineIndex::new(self.map.text(f))))
            .collect();
        for d in &self.analysis.diagnostics {
            let Some(uri) = self.uris.get(&d.span.file) else {
                continue;
            };
            out.get_mut(uri)
                .unwrap()
                .push(self.lsp_diagnostic(d, &indexes));
        }
        out
    }

    fn lsp_diagnostic(&self, d: &Diagnostic, indexes: &HashMap<FileId, LineIndex>) -> Value {
        let location = |span: Span| -> Option<Value> {
            Some(json!({
                "uri": self.uris.get(&span.file)?,
                "range": indexes.get(&span.file)?.range(span),
            }))
        };
        let mut related = Vec::new();
        let mut add = |span: Span, message: String| {
            if let Some(loc) = location(span) {
                related.push(json!({ "location": loc, "message": message }));
            }
        };
        if let Some(label) = &d.primary_label {
            add(d.span, label.clone());
        }
        for label in &d.labels {
            add(label.span, label.message.clone());
        }
        for note in &d.notes {
            add(d.span, format!("note: {note}"));
        }
        let severity = match d.severity {
            Severity::Error => 1,
            Severity::Warning => 2,
        };
        let mut out = json!({
            "range": indexes[&d.span.file].range(d.span),
            "severity": severity,
            "source": "ouro",
            "message": d.message,
        });
        if !related.is_empty() {
            out["relatedInformation"] = Value::Array(related);
        }
        out
    }

    /// The LSP `Hover` at `position` in the document `uri`.
    pub fn hover(&self, uri: &str, position: &Value) -> Value {
        let Some((file, found)) = self.find(uri, position) else {
            return Value::Null;
        };
        let index = LineIndex::new(self.map.text(file));
        match found.hover {
            Some(h) => json!({
                "contents": { "kind": "markdown", "value": super::builtins::markdown(&h) },
                "range": index.range(found.span),
            }),
            None => Value::Null,
        }
    }

    /// The LSP `SemanticTokens` of the document `uri`: its calls that can
    /// raise.
    pub fn semantic_tokens(&self, uri: &str) -> Value {
        let Some(file) = self.file_of(uri) else {
            return Value::Null;
        };
        let spans = super::nav::raising_callees(&self.analysis, file);
        super::analysis::encode_tokens(self.map.text(file), &spans)
    }

    /// The LSP `Location` of the declaration of the name at `position`.
    pub fn definition(&self, uri: &str, position: &Value) -> Value {
        let Some((_, found)) = self.find(uri, position) else {
            return Value::Null;
        };
        let Some(span) = found.definition else {
            return Value::Null;
        };
        // A definition in the prelude has no file to jump to.
        let Some(target) = self.uris.get(&span.file) else {
            return Value::Null;
        };
        let index = LineIndex::new(self.map.text(span.file));
        json!({ "uri": target, "range": index.range(span) })
    }

    fn find(&self, uri: &str, position: &Value) -> Option<(FileId, super::nav::Found)> {
        let file = self.file_of(uri)?;
        let pos = LineIndex::new(self.map.text(file)).offset_of(position)?;
        let found = super::nav::at(&self.analysis, file, pos)?;
        Some((file, found))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = "\
record Item:
    name: str
    private secret: int

def make(n: str) -> Item:
    return Item(name=n, secret=1)

def size(i: Item) -> int:
    return i.secret
";
    const MAIN: &str = "\
from lib import Item, size
import lib

def main() -> None:
    a = lib.make(\"x\")
    print(size(a))
    b: Item = a
    print(b.name)
";

    fn project(tag: &str, main: &str, lib: &str) -> (PathBuf, HashMap<String, String>) {
        let dir = std::env::temp_dir().join(format!("ouro-lsp-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.ouro"), "").unwrap();
        std::fs::write(dir.join("lib.ouro"), "").unwrap();
        let mut docs = HashMap::new();
        docs.insert(path_to_uri(&dir.join("main.ouro")), main.to_string());
        docs.insert(path_to_uri(&dir.join("lib.ouro")), lib.to_string());
        (dir, docs)
    }

    fn pos(text: &str, needle: &str, n: usize) -> Value {
        let at = text.match_indices(needle).nth(n).unwrap().0;
        LineIndex::new(text).position(at)
    }

    #[test]
    fn unsaved_buffers_are_checked_as_a_project() {
        let (dir, docs) = project("diag", MAIN, LIB);
        let main_uri = path_to_uri(&dir.join("main.ouro"));
        let lib_uri = path_to_uri(&dir.join("lib.ouro"));
        let c = check(&docs, &main_uri).unwrap();
        let d = c.diagnostics();
        assert_eq!(d[&main_uri], Vec::<Value>::new(), "{:?}", d[&main_uri]);
        assert_eq!(d[&lib_uri], Vec::<Value>::new());

        // An edit to lib.ouro that removes `size` breaks main.ouro only.
        let mut docs = docs;
        docs.insert(lib_uri.clone(), LIB.replace("def size", "def sizes"));
        let d = check(&docs, &main_uri).unwrap().diagnostics();
        assert_eq!(d[&main_uri].len(), 1, "{:?}", d[&main_uri]);
        assert!(d[&main_uri][0]["message"]
            .as_str()
            .unwrap()
            .contains("size"));
        assert_eq!(d[&lib_uri], Vec::<Value>::new());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn definitions_and_hover_cross_files() {
        let (dir, docs) = project("nav", MAIN, LIB);
        let main_uri = path_to_uri(&dir.join("main.ouro"));
        let lib_uri = path_to_uri(&dir.join("lib.ouro"));
        let c = check(&docs, &main_uri).unwrap();
        let lib_line = |needle: &str| pos(LIB, needle, 0)["line"].clone();
        let def = |needle: &str, n: usize| c.definition(&main_uri, &pos(MAIN, needle, n));
        // A call of an imported function, a type annotation, `m.f`.
        for (needle, n, decl) in [
            ("size(a)", 0, "def size"),
            ("Item = a", 0, "record Item"),
            ("make", 0, "def make"),
        ] {
            let d = def(needle, n);
            assert_eq!(d["uri"], json!(lib_uri), "{needle}: {d}");
            assert_eq!(d["range"]["start"]["line"], lib_line(decl), "{needle}: {d}");
        }
        // The names on the import line itself, and the module path.
        for (needle, decl) in [("size", "def size"), ("Item", "record Item")] {
            let d = def(needle, 0);
            assert_eq!(d["uri"], json!(lib_uri), "import {needle}: {d}");
            assert_eq!(
                d["range"]["start"]["line"],
                lib_line(decl),
                "import {needle}: {d}"
            );
        }
        let d = def("lib", 0);
        assert_eq!(d["uri"], json!(lib_uri), "{d}");
        let h = c.hover(&main_uri, &pos(MAIN, "lib", 0));
        assert!(
            h["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("module lib"),
            "{h}"
        );
        let h = c.hover(&main_uri, &pos(MAIN, "size(a)", 0));
        assert!(
            h["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("def size(i: Item) -> int"),
            "{h}"
        );
        let h = c.hover(&main_uri, &pos(MAIN, "make", 0));
        assert!(
            h["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("def make"),
            "{h}"
        );
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn ledger_example_has_no_diagnostics_and_navigates_across_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/ledger");
        let root = root.canonicalize().unwrap();
        let main = root.join("main.ouro");
        let main_uri = path_to_uri(&main);
        let c = check(&HashMap::new(), &main_uri).unwrap();
        let d = c.diagnostics();
        assert!(d.values().all(Vec::is_empty), "{d:?}");
        let text = std::fs::read_to_string(&main).unwrap();
        // `InvoiceRecognition.descriptor` is the posting declared in invoices.ouro.
        let def = c.definition(&main_uri, &pos(&text, "descriptor", 0));
        assert!(
            def["uri"].as_str().unwrap().ends_with("invoices.ouro"),
            "{def}"
        );
        // A hook's name in the posting jumps to the contract in ledger.ouro.
        let inv = root.join("invoices.ouro");
        let inv_uri = path_to_uri(&inv);
        let itext = std::fs::read_to_string(&inv).unwrap();
        let first_hook = itext[itext.find("posting InvoiceRecognition").unwrap()..]
            .find("def ")
            .map(|i| i + itext.find("posting InvoiceRecognition").unwrap() + 4)
            .unwrap();
        let p = LineIndex::new(&itext).position(first_hook);
        let def = c.definition(&inv_uri, &p);
        assert!(
            def["uri"].as_str().unwrap().ends_with("ledger.ouro"),
            "{def}"
        );
    }

    #[test]
    fn a_file_outside_any_project_is_not_a_project() {
        assert!(check(&HashMap::new(), "untitled:Untitled-1").is_none());
    }
}
