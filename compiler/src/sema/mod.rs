//! Semantic analysis: name resolution, type checking, and the analyses
//! after it (return paths, unreachable code, discards, unused names).

pub mod check;
pub mod exhaust;
pub mod flow;
pub mod modules;
pub mod resolve;
pub mod types;
pub mod unused;

use crate::diag::Diagnostic;
use crate::span::{FileId, Span};
use crate::syntax::ast::Module;

pub use check::Typed;

/// Gives the text of each file, for quoting code in messages.
pub type Srcs<'a> = &'a (dyn Fn(FileId) -> &'a str + Sync);

/// Resolve and type-check one parsed file. `src` is its text (used to quote
/// code in messages); `syntax_errors` are the spans of the parser's
/// diagnostics for it. Diagnostics are in no particular order.
pub fn analyze(module: &Module, src: &str, syntax_errors: &[Span]) -> (Typed, Vec<Diagnostic>) {
    let program = modules::Program::single(module.span.file, "main", module.clone());
    analyze_program(&program, &|_| src, syntax_errors)
}

/// Resolve and type-check a whole linked program. `src` gives each file's
/// text; `syntax_errors` are the spans of every parser diagnostic.
pub fn analyze_program<'a>(
    program: &'a modules::Program,
    src: Srcs<'a>,
    syntax_errors: &'a [Span],
) -> (Typed, Vec<Diagnostic>) {
    crate::stack::with_large_stack(|| analyze_here(program, src, syntax_errors))
}

fn analyze_here<'a>(
    program: &'a modules::Program,
    src: Srcs<'a>,
    syntax_errors: &'a [Span],
) -> (Typed, Vec<Diagnostic>) {
    let module = &program.module;
    let (res, mut diags) = resolve::resolve(program);
    diags.extend(unused::unused(module, &res, syntax_errors));
    let (typed, more) = check::check(module, src, res, syntax_errors);
    diags.extend(more);
    // The prelude isn't a file anyone can look at: a label that points into
    // it ("`Result` is declared here") is dropped.
    for d in &mut diags {
        d.labels.retain(|l| l.span.file != modules::PRELUDE_FILE);
    }
    (typed, diags)
}
