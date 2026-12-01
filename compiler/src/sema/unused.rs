//! Warnings for unused local bindings and unused top-level functions.
//!
//! - A local binding (`x = e`, `x: T = e`, including ones inside branches,
//!   and the `x` of a comprehension's `for x in xs`) that is never used
//!   warns at its name. `for _ in xs` binds nothing.
//! - A top-level function that is never referenced from another function
//!   warns at its name. A function that only calls itself is still unused.
//!   `main` is exempt. A file without `main` is a library module, whose
//!   functions are for other files to call, so it gets no function
//!   warnings.
//! - Parameters are never warned about.
//! - Names starting with `_` are exempt.
//!
//! Parser recovery can drop code, and with it the only use of a name, so
//! these warnings stay quiet where a syntax error could be the cause:
//! local warnings are skipped in a function that contains a syntax error,
//! and function warnings in a file that contains one. Likewise an unknown
//! name is often a misspelled use of a local (`subtotl` for `subtotal`), so
//! a function with an unknown name gets no local warnings either.

use crate::diag::Diagnostic;
use crate::sema::resolve::{FuncId, Item, LocalKind, Res, Resolution};
use crate::span::Span;
use crate::syntax::ast::Module;

const NOTE: &str = "prefix it with `_` if this is intentional";

pub fn unused(module: &Module, res: &Resolution, syntax_errors: &[Span]) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let contains = |outer: Span, inner: Span| {
        outer.file == inner.file && outer.start <= inner.start && inner.start <= outer.end
    };
    let funcs = res.func_locs.len();
    let damaged: Vec<bool> = (0..funcs)
        .map(|f| res.func_decl(module, FuncId(f as u32)))
        .map(|d| {
            syntax_errors
                .iter()
                .chain(&res.unknown)
                .any(|&e| contains(d.span, e))
        })
        .collect();

    let mut local_used = vec![false; res.locals.len()];
    // Whether each function is referenced from outside its own body.
    let mut func_used = vec![false; funcs];
    for (&span, &r) in &res.uses {
        match r {
            Res::Local(id) => local_used[id.0 as usize] = true,
            Res::Func(FuncId(f)) | Res::Value(FuncId(f)) => {
                let own = res.func_decl(module, FuncId(f));
                if !contains(own.span, span) {
                    func_used[f as usize] = true;
                }
            }
            Res::Builtin(_) | Res::Type(_) | Res::Ctor(..) => {}
        }
    }

    for (i, local) in res.locals.iter().enumerate() {
        if local.kind == LocalKind::Param
            || local_used[i]
            || local.name.starts_with('_')
            || damaged[local.func.0 as usize]
        {
            continue;
        }
        diags.push(
            Diagnostic::warning(local.span, format!("`{}` is never used", local.name))
                .with_note(NOTE),
        );
    }

    if syntax_errors.is_empty() && res.main_func().is_some() {
        for (i, &used) in func_used.iter().enumerate() {
            let id = FuncId(i as u32);
            // Methods and properties are reached through values; only
            // top-level functions are reported.
            if !res.is_top_level(id) {
                continue;
            }
            let decl = res.func_decl(module, id);
            let name = &decl.name.name;
            // Only the first of duplicate definitions is resolvable.
            let m = res.func_module(id);
            let is_first = res.scopes[m].own.get(name) == Some(&Item::Func(id));
            // A public function of another module is for others to use.
            let library = Some(m) != res.entry && decl.private.is_none();
            if used || name == "main" || name.starts_with('_') || !is_first || library {
                continue;
            }
            diags.push(
                Diagnostic::warning(decl.name.span, format!("function `{name}` is never called"))
                    .with_note(NOTE),
            );
        }
    }
    diags
}

#[cfg(test)]
mod tests {
    use crate::span::FileId;
    use crate::syntax::parser::parse;

    fn warnings(src: &str) -> Vec<String> {
        let out = parse(FileId(0), src);
        let errors: Vec<_> = out.diagnostics.iter().map(|d| d.span).collect();
        let (_, diags) = crate::sema::analyze(&out.module, src, &errors);
        diags
            .into_iter()
            .filter(|d| !d.is_error())
            .map(|d| d.message)
            .collect()
    }

    #[test]
    fn unused_locals_including_in_branches() {
        let src = "\
def main() -> None:
    a = 1
    b = 2
    if b > 0:
        c = 3
    else:
        d = 4
        print(d)
";
        assert_eq!(warnings(src), ["`a` is never used", "`c` is never used"]);
    }

    #[test]
    fn unused_comprehension_names() {
        let src = "\
def main() -> None:
    xs = [0 for i in range(3)]
    ys = [0 for _ in xs]
    zs = [0 for _i in ys]
    print(len([x for x in zs]))
";
        assert_eq!(warnings(src), ["`i` is never used"]);
    }

    #[test]
    fn parameters_and_underscore_names_are_exempt() {
        let src = "\
def f(unused_param: int) -> None:
    _x = 1
    _ = f(2)

def main() -> None:
    f(1)
";
        assert!(warnings(src).is_empty(), "{:?}", warnings(src));
    }

    #[test]
    fn unused_functions() {
        let src = "\
def helper() -> int:
    return 1

def countdown(n: int) -> None:
    if n > 0:
        countdown(n - 1)

def _private() -> None:
    pass

def used() -> None:
    pass

def main() -> None:
    used()
";
        assert_eq!(
            warnings(src),
            [
                "function `helper` is never called",
                "function `countdown` is never called"
            ]
        );
    }

    #[test]
    fn quiet_where_a_syntax_error_may_have_dropped_a_use() {
        let src = "\
def helper() -> int:
    return 1

def broken() -> None:
    x = 1
    print(x +

def main() -> None:
    y = 2
";
        // `y` is in an undamaged function; `x` and `helper` might have been
        // used by the code that failed to parse.
        assert_eq!(warnings(src), ["`y` is never used"]);
    }

    #[test]
    fn quiet_about_a_local_whose_use_may_be_misspelled() {
        let src = "\
def f() -> int:
    subtotal = 1
    return subtotl

def main() -> None:
    print(f())
";
        assert!(warnings(src).is_empty(), "{:?}", warnings(src));
    }

    #[test]
    fn a_library_module_has_no_function_warnings() {
        let src = "\
def helper() -> int:
    return 1
";
        assert!(warnings(src).is_empty(), "{:?}", warnings(src));
    }

    #[test]
    fn methods_are_checked_but_never_reported_unused() {
        let src = "\
record R:
    a: int

    def m(self) -> int:
        spare = 1
        return helper(self.a)

    property p(self) -> int:
        return self.a

def helper(n: int) -> int:
    return n

def main() -> None:
    print(R(a=1).a)
";
        // `helper` is only called from a method: that counts as a use.
        assert_eq!(warnings(src), ["`spare` is never used"]);
    }
}
