//! Typed errors: `raises` clauses, `raise`, `try`/`except`, and where the
//! errors of a call go. See `docs/decisions.md` ("Errors").

use super::*;

/// One error that can leave a site: a failing call or a `raise`.
#[derive(Clone, Debug)]
pub(super) struct Raised {
    pub ty: DefId,
    pub site: Span,
    /// The callee as written; `None` for a `raise`.
    pub callee: Option<String>,
    /// Set when a `try` handled only some values of the type.
    pub partial: Option<String>,
}

enum NotError {
    Generic,
    Other,
}

impl Checker<'_> {
    fn tname(&self, t: DefId) -> String {
        self.typed.types[t.0 as usize].name.clone()
    }

    /// "`A`", "`A` and `B`", "`A`, `B` and `C`" (`conj` is "and" or "or").
    fn ticks(&self, ts: &[DefId], conj: &str) -> String {
        let names: Vec<String> = ts.iter().map(|t| format!("`{}`", self.tname(*t))).collect();
        match names.split_last() {
            None => String::new(),
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} {conj} {last}", rest.join(", ")),
        }
    }

    fn bar(&self, ts: &[DefId]) -> String {
        ts.iter()
            .map(|t| self.tname(*t))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn error_type_of(&self, t: &Type) -> Result<DefId, NotError> {
        match t {
            Type::Named(id, _, targs) => {
                let info = &self.typed.types[id.0 as usize];
                match info.kind {
                    TypeKind::Record(_) | TypeKind::Enum(_) => {
                        if !info.params.is_empty() || !targs.is_empty() {
                            Err(NotError::Generic)
                        } else {
                            Ok(*id)
                        }
                    }
                    _ => Err(NotError::Other),
                }
            }
            _ => Err(NotError::Other),
        }
    }

    fn not_an_error(&mut self, span: Span, t: &Type, why: NotError) {
        let mut d = Diagnostic::error(span, format!("`{t}` can't be raised"));
        d = match why {
            NotError::Generic => d.with_note("error types can't take type parameters yet"),
            NotError::Other => d
                .with_primary_label(format!("this is `{t}`"))
                .with_note("an error is a value of a `record` or `enum` type you declare, for example a `record ParseError` with a `message: str` field"),
        };
        self.err(d);
    }

    /// The error types of a `raises` clause, with each type's span.
    fn lower_raises(&mut self, r: &Raises, quiet: bool) -> (Vec<DefId>, Vec<Span>) {
        let mut out: Vec<DefId> = Vec::new();
        let mut spans = Vec::new();
        for te in &r.types {
            let t = self.lower(te, quiet);
            if t.is_error() {
                continue;
            }
            match self.error_type_of(&t) {
                Ok(id) => {
                    if out.contains(&id) {
                        self.err(Diagnostic::error(
                            te.span,
                            format!("`{t}` is listed twice in `raises`"),
                        ));
                        continue;
                    }
                    out.push(id);
                    spans.push(te.span);
                    self.error_set.insert(id);
                }
                Err(why) => {
                    if !quiet {
                        self.not_an_error(te.span, &t, why);
                    }
                }
            }
        }
        (out, spans)
    }

    /// The `raises` of a `def` or `property` (not a hook).
    pub(super) fn def_raises(
        &mut self,
        i: usize,
        decl: &Decl,
        quiet: bool,
    ) -> (Vec<DefId>, Vec<Span>, Option<Span>) {
        let Some(r) = &decl.raises else {
            return (Vec::new(), Vec::new(), None);
        };
        if decl.head == DeclHead::Property {
            self.err(
                Diagnostic::error(r.span, "a property can't raise")
                    .with_note("make it a method: `def name(self) -> T raises E:`"),
            );
            return (Vec::new(), Vec::new(), None);
        }
        if self.typed.res.main_func() == Some(FuncId(i as u32)) {
            self.err(
                Diagnostic::error(r.span, "`main` can't raise")
                    .with_primary_label("remove this")
                    .with_note("there is nothing above `main` to handle an error; catch it inside `main` with `try`/`except`"),
            );
            return (Vec::new(), Vec::new(), None);
        }
        let (t, s) = self.lower_raises(r, quiet);
        (t, s, Some(r.span))
    }

    /// The `raises` of a hook as written.
    pub(super) fn hook_raises(
        &mut self,
        decl: &Decl,
        quiet: bool,
    ) -> (Vec<DefId>, Vec<Span>, Option<Span>) {
        match &decl.raises {
            Some(r) => {
                let (t, s) = self.lower_raises(r, quiet);
                (t, s, Some(r.span))
            }
            None => (Vec::new(), Vec::new(), None),
        }
    }

    /// An implementation's hook can raise only what the contract's does.
    pub(super) fn check_hook_raises(
        &mut self,
        cty: &Type,
        decl: &Decl,
        hook_func: FuncId,
        raises: &[DefId],
        spans: &[Span],
    ) {
        let Some(hsig) = self.typed.sigs[hook_func.0 as usize].clone() else {
            return;
        };
        let hook_decl = self.typed.res.func_decl(self.module, hook_func);
        let x = self.current_impl_name(decl);
        let c = match cty {
            Type::Named(_, n, _) => n.to_string(),
            _ => cty.to_string(),
        };
        let hook = &decl.name.name;
        for (t, sp) in raises.iter().zip(spans) {
            if hsig.raises.contains(t) {
                continue;
            }
            let n = self.tname(*t);
            self.err(
                Diagnostic::error(
                    *sp,
                    format!("`{x}.{hook}` can raise `{n}`, which `{c}.{hook}` doesn't declare"),
                )
                .with_label(
                    hook_decl.name.span,
                    format!("`{c}.{hook}` is declared here"),
                )
                .with_note("an implementation can raise only what its contract's hook declares"),
            );
        }
    }

    fn current_impl_name(&self, decl: &Decl) -> String {
        for (i, loc) in self.typed.res.func_locs.iter().enumerate() {
            let d = self.typed.res.func_decl(self.module, FuncId(i as u32));
            if std::ptr::eq(d, decl) {
                if let Some(o) = loc.owner {
                    return self.tname(o);
                }
            }
        }
        String::new()
    }

    // ----- where errors go ------------------------------------------------

    /// Record that a call can raise.
    pub(super) fn note_call_raises(&mut self, call: &Expr, func: &Expr) {
        let callee = match self.typed.res.uses.get(&func.span) {
            Some(Res::Func(f)) => Some(*f),
            _ => match self.typed.calls.get(&call.span) {
                Some(CallKind::Method { func, .. }) => Some(*func),
                Some(CallKind::ImplHook(f)) => Some(*f),
                Some(CallKind::Hook) => match &func.kind {
                    ExprKind::Field { name, .. } => match self.typed.member_refs.get(&name.span) {
                        Some(MemberRef::Func(f)) => Some(*f),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            },
        };
        let Some(f) = callee else { return };
        let Some(Some(sig)) = self.typed.sigs.get(f.0 as usize) else {
            // The callee's header has a syntax error: it may raise.
            if let Some(fc) = self.func.as_mut() {
                fc.unsure = true;
            }
            return;
        };
        if sig.raises.is_empty() {
            return;
        }
        let raises = sig.raises.clone();
        self.typed.raising_calls.insert(call.span, raises.clone());
        let name_span = match &func.kind {
            ExprKind::Field { name, .. } => name.span,
            _ => func.span,
        };
        self.typed.raising_callees.insert(name_span, raises.clone());
        let text = self.snippet(func.span).to_string();
        let items = raises
            .into_iter()
            .map(|ty| Raised {
                ty,
                site: call.span,
                callee: Some(text.clone()),
                partial: None,
            })
            .collect();
        self.raise_out(items);
    }

    /// Send errors outward: to the enclosing `try` body or one-line
    /// `except`, or out of the function.
    pub(super) fn raise_out(&mut self, items: Vec<Raised>) {
        if items.is_empty() {
            return;
        }
        if self.func.is_none() {
            let mut seen = HashSet::new();
            for it in &items {
                if !seen.insert(it.site) {
                    continue;
                }
                let tys: Vec<DefId> = items
                    .iter()
                    .filter(|o| o.site == it.site)
                    .map(|o| o.ty)
                    .collect();
                let callee = it.callee.clone().unwrap_or_default();
                let list = self.ticks(&tys, "and");
                self.err(
                    Diagnostic::error(
                        it.site,
                        format!("a top-level value can't call `{callee}`, which can raise {list}"),
                    )
                    .with_note(format!("compute it in a function that declares `raises {}`, or handle the error there", self.bar(&tys))),
                );
            }
            return;
        }
        if let Some(frame) = self.frames.last_mut() {
            for it in items {
                if !frame.iter().any(|o| o.site == it.site && o.ty == it.ty) {
                    frame.push(it);
                }
            }
            return;
        }
        self.boundary(items);
    }

    /// Errors reaching the end of the function must be declared.
    fn boundary(&mut self, items: Vec<Raised>) {
        let (declared, is_main, name, name_span) = {
            let f = self.func.as_ref().expect("in a function");
            (f.raises.clone(), f.is_main, f.name.clone(), f.name_span)
        };
        let mut sites: Vec<Span> = Vec::new();
        for it in &items {
            if !sites.contains(&it.site) {
                sites.push(it.site);
            }
        }
        for site in sites {
            let group: Vec<&Raised> = items.iter().filter(|i| i.site == site).collect();
            let mut undeclared: Vec<DefId> = Vec::new();
            for it in &group {
                if declared.contains(&it.ty) {
                    self.func.as_mut().unwrap().used.insert(it.ty);
                } else if !undeclared.contains(&it.ty) {
                    undeclared.push(it.ty);
                }
            }
            if undeclared.is_empty() {
                continue;
            }
            let list = self.ticks(&undeclared, "and");
            let callee = group[0].callee.clone();
            let add = if declared.is_empty() {
                format!(
                    "add `raises {}` to `{name}`, or handle it with `try`/`except`",
                    self.bar(&undeclared)
                )
            } else {
                format!(
                    "add {} to the `raises` of `{name}`, or handle it with `try`/`except`",
                    list
                )
            };
            let mut d = match (&callee, is_main) {
                (Some(c), false) => Diagnostic::error(
                    site,
                    format!("`{c}` can raise {list}, which `{name}` doesn't declare"),
                )
                .with_primary_label(format!("this call can raise {list}"))
                .with_label(name_span, format!("`{name}` is declared here"))
                .with_note(add),
                (Some(c), true) => Diagnostic::error(
                    site,
                    format!("`{c}` can raise {list}, which `main` can't pass on"),
                )
                .with_primary_label(format!("this call can raise {list}"))
                .with_note(format!(
                    "handle it here with `try`/`except`, or `x = {c}(...) except e: ...`"
                )),
                (None, false) => Diagnostic::error(
                    site,
                    format!(
                        "`{name}` doesn't declare `raises {}`",
                        self.bar(&undeclared)
                    ),
                )
                .with_primary_label(format!("this raises {list}"))
                .with_note(add),
                (None, true) => Diagnostic::error(site, "`main` can't raise")
                    .with_primary_label(format!("this raises {list}"))
                    .with_note(
                        "handle the problem here instead, for example print it and `return`",
                    ),
            };
            let mut seen: Vec<&String> = Vec::new();
            for it in &group {
                if let Some(p) = &it.partial {
                    if !seen.contains(&p) {
                        seen.push(p);
                        d = d.with_note(p.clone());
                    }
                }
            }
            self.err(d);
        }
    }

    /// C9: a declared error type nothing in the body raises.
    pub(super) fn unused_raises(&mut self, body: Span) {
        let Some(f) = &self.func else { return };
        if f.exempt || f.unsure {
            return;
        }
        // An unknown name in the body may be the call that would raise.
        let unknown = self
            .typed
            .res
            .unknown
            .iter()
            .any(|u| u.file == body.file && body.start <= u.start && u.end <= body.end);
        if unknown {
            return;
        }
        let mut out = Vec::new();
        for (i, t) in f.raises.iter().enumerate() {
            if !f.used.contains(t) {
                if let Some(&sp) = f.raises_spans.get(i) {
                    out.push((*t, sp, f.name.clone()));
                }
            }
        }
        for (t, sp, name) in out {
            let n = self.tname(t);
            self.err(
                Diagnostic::error(
                    sp,
                    format!("`{name}` declares `raises {n}`, but nothing in it raises `{n}`"),
                )
                .with_primary_label("remove it from `raises`"),
            );
        }
    }

    // ----- raise ----------------------------------------------------------

    pub(super) fn raise_stmt(&mut self, stmt: &Stmt, value: Option<&Expr>) {
        match value {
            Some(e) => {
                let t = self.synth(e);
                if t.is_error() {
                    return;
                }
                match self.error_type_of(&t) {
                    Ok(id) => {
                        self.error_set.insert(id);
                        self.typed.raises_at.insert(stmt.span, id);
                        self.raise_out(vec![Raised {
                            ty: id,
                            site: stmt.span,
                            callee: None,
                            partial: None,
                        }]);
                    }
                    Err(why) => self.not_an_error(e.span, &t, why),
                }
            }
            None => match self.handlers.last() {
                Some(Some(types)) => {
                    let items = types
                        .iter()
                        .map(|&ty| Raised {
                            ty,
                            site: stmt.span,
                            callee: None,
                            partial: None,
                        })
                        .collect();
                    self.raise_out(items);
                }
                _ => {
                    self.err(
                        Diagnostic::error(
                            stmt.span,
                            "a bare `raise` only works inside an `except` block",
                        )
                        .with_note("it raises the error being handled again; elsewhere, write `raise <error>`"),
                    );
                }
            },
        }
    }

    // ----- try / except ---------------------------------------------------

    fn line_of(&self, span: Span) -> usize {
        let src = (self.srcs)(span.file);
        1 + src[..span.start.min(src.len())].matches('\n').count()
    }

    pub(super) fn try_stmt(&mut self, stmt: &Stmt, body: &Block, arms: &[ExceptArm]) {
        let before = self.diags.len();
        self.frames.push(Vec::new());
        self.block(body);
        let raised = self.frames.pop().unwrap_or_default();
        let mut rtypes: Vec<DefId> = Vec::new();
        for r in &raised {
            if !rtypes.contains(&r.ty) {
                rtypes.push(r.ty);
            }
        }
        if rtypes.is_empty() {
            // An unknown name in the body may be the call that would raise.
            let unknown = self.typed.res.unknown.iter().any(|u| {
                u.file == body.span.file && body.span.start <= u.start && u.end <= body.span.end
            });
            if !self.damaged && !unknown && self.diags.len() == before {
                self.err(
                    Diagnostic::error(
                        Span::new(stmt.span.file, stmt.span.start, stmt.span.start + 3),
                        "nothing in this `try` can raise",
                    )
                    .with_primary_label("no call or `raise` in this block can fail")
                    .with_note("remove the `try`"),
                );
            }
            for arm in arms {
                if let Some(g) = &arm.guard {
                    self.condition(g);
                }
                self.block(&arm.body);
            }
            return;
        }
        let types = self.typed.types.clone();
        let env = exhaust::Env { types: &types };
        let mut rows: HashMap<DefId, Vec<Vec<P>>> = HashMap::new();
        let mut arm_alts: Vec<Vec<(DefId, TPat)>> = Vec::new();
        let mut any_error = self.damaged;
        for arm in arms {
            let errors_before = self.diags.len();
            self.pat_broken = false;
            let uncovered: Vec<DefId> = rtypes
                .iter()
                .copied()
                .filter(|t| {
                    let ty = self.named_type(*t);
                    let r = rows.get(t).cloned().unwrap_or_default();
                    exhaust::missing(&env, &r, &[ty]).is_some()
                })
                .collect();
            let alts = match &arm.pattern {
                None => rtypes
                    .iter()
                    .map(|&t| (t, TPat::wild(self.named_type(t))))
                    .collect(),
                Some(p) => self.except_pattern(p, &rtypes, &uncovered),
            };
            let arm_error = self.diags.len() > errors_before || self.pat_broken;
            any_error |= arm_error;
            let mut kept: Vec<(DefId, TPat)> = Vec::new();
            for (t, tp) in &alts {
                let ty = self.named_type(*t);
                let r = rows.get(t).cloned().unwrap_or_default();
                if exhaust::useful(&env, &r, &[tp.skeleton()], &[ty]) {
                    kept.push((*t, tp.clone()));
                }
            }
            if kept.is_empty() && !arm_error && !self.damaged {
                let end = arm
                    .pattern
                    .as_ref()
                    .map_or(arm.span.start + "except".len(), |p| p.span.end);
                let span = Span::new(arm.span.file, arm.span.start, end);
                self.err(
                    Diagnostic::error(span, "this `except` can never run")
                        .with_primary_label(
                            "every error it would catch is handled by the clauses above",
                        )
                        .with_note(
                            "remove it, or move it above the clause that handles those errors",
                        ),
                );
            }
            let mut applic: Vec<DefId> = Vec::new();
            for (t, _) in &kept {
                if !applic.contains(t) {
                    applic.push(*t);
                }
            }
            self.handlers.push(Some(applic));
            let mark = self.narrow.len();
            if let Some(g) = &arm.guard {
                self.condition(g);
                let (when_true, _) = self.facts(g);
                self.narrow.extend(when_true);
            }
            self.block(&arm.body);
            self.narrow.truncate(mark);
            self.handlers.pop();
            if arm.guard.is_none() {
                for (t, tp) in &kept {
                    rows.entry(*t).or_default().push(vec![tp.skeleton()]);
                }
            }
            arm_alts.push(kept);
        }
        // What passes up.
        let mut covered: Vec<DefId> = Vec::new();
        let mut residual: Vec<Raised> = Vec::new();
        let line = self.line_of(stmt.span);
        for &t in &rtypes {
            let ty = self.named_type(t);
            let r = rows.get(&t).cloned().unwrap_or_default();
            match exhaust::missing(&env, &r, std::slice::from_ref(&ty)) {
                None => covered.push(t),
                Some(_) if any_error => covered.push(t),
                Some(ex) => {
                    let partial = (!r.is_empty()).then(|| {
                        let shown = exhaust::show(&env, &ex[0], &ty);
                        format!(
                            "the `except` clauses at line {line} handle only some `{}` values: `{shown}` isn't handled",
                            self.tname(t)
                        )
                    });
                    for it in raised.iter().filter(|i| i.ty == t) {
                        let mut it = it.clone();
                        it.partial = partial.clone().or(it.partial);
                        residual.push(it);
                    }
                }
            }
        }
        self.typed.tries.insert(
            stmt.span,
            TryInfo {
                types: rtypes,
                arms: arm_alts,
                covered,
            },
        );
        self.raise_out(residual);
    }

    fn all_wild(&self, rtypes: &[DefId]) -> Vec<(DefId, TPat)> {
        rtypes
            .iter()
            .map(|&t| (t, TPat::wild(self.named_type_ref(t))))
            .collect()
    }

    fn named_type_ref(&self, t: DefId) -> Type {
        Type::Named(t, self.tname(t).as_str().into(), Vec::new())
    }

    fn one_type_error(&mut self, span: Span, name: &str, ts: &[DefId]) {
        let list = self.ticks(ts, "or");
        let first = self.tname(ts[0]);
        self.err(
            Diagnostic::error(
                span,
                format!("`{name}` would be {list}; a name can hold only one type"),
            )
            .with_note(format!(
                "write one clause per type: `except {first} as {name}:`"
            )),
        );
    }

    /// Resolve an `except` pattern against the error types `rtypes` that can
    /// reach it: the alternatives it can catch, per type.
    fn except_pattern(
        &mut self,
        p: &Pattern,
        rtypes: &[DefId],
        uncovered: &[DefId],
    ) -> Vec<(DefId, TPat)> {
        match &p.kind {
            PatternKind::Error => {
                self.pat_broken = true;
                self.all_wild(rtypes)
            }
            PatternKind::Wildcard => self.all_wild(rtypes),
            PatternKind::Paren(inner) => self.except_pattern(inner, rtypes, uncovered),
            PatternKind::Binding(ident) => {
                let Some(&id) = self.typed.res.bindings.get(&ident.span) else {
                    return self.all_wild(rtypes);
                };
                match uncovered {
                    [t] => {
                        let ty = self.named_type_ref(*t);
                        self.typed.local_types[id.0 as usize] = ty.clone();
                        vec![(
                            *t,
                            TPat {
                                kind: TPatKind::Bind(id),
                                ty,
                            },
                        )]
                    }
                    [] => self.all_wild(rtypes),
                    many => {
                        self.one_type_error(p.span, &ident.name, many);
                        self.all_wild(rtypes)
                    }
                }
            }
            PatternKind::As { pat, name } => {
                let inner = self.except_pattern(pat, rtypes, uncovered);
                let Some(&id) = self.typed.res.bindings.get(&name.span) else {
                    return inner;
                };
                let mut tys: Vec<DefId> = Vec::new();
                for (t, _) in &inner {
                    if !tys.contains(t) {
                        tys.push(*t);
                    }
                }
                if tys.len() > 1 {
                    self.one_type_error(name.span, &name.name, &tys);
                    return inner;
                }
                if let Some(&t) = tys.first() {
                    self.typed.local_types[id.0 as usize] = self.named_type_ref(t);
                }
                inner
                    .into_iter()
                    .map(|(t, tp)| {
                        let ty = tp.ty.clone();
                        (
                            t,
                            TPat {
                                kind: TPatKind::As(Box::new(tp), id),
                                ty,
                            },
                        )
                    })
                    .collect()
            }
            PatternKind::Or(alts) => {
                let mut out = Vec::new();
                let mut firsts = Vec::new();
                for a in alts {
                    let r = self.except_pattern(a, rtypes, uncovered);
                    if let Some((_, tp)) = r.first() {
                        firsts.push(tp.clone());
                    }
                    out.extend(r);
                }
                if firsts.len() == alts.len() {
                    self.check_or_bindings(alts, &firsts);
                }
                out
            }
            PatternKind::Ctor { name, args } => self.except_ctor(p, name, args.as_deref(), rtypes),
            PatternKind::Tuple(_) => {
                self.bad_except_pattern(p, true);
                Vec::new()
            }
            PatternKind::Literal(_) | PatternKind::None | PatternKind::List { .. } => {
                self.bad_except_pattern(p, false);
                Vec::new()
            }
        }
    }

    fn bad_except_pattern(&mut self, p: &Pattern, tuple: bool) {
        let mut d = Diagnostic::error(
            p.span,
            "an `except` pattern must match an error: a type, one of its cases, or `_`",
        );
        if tuple {
            d = d.with_note("to catch several types, write `except A | B:`");
        }
        self.err(d);
    }

    fn except_ctor(
        &mut self,
        p: &Pattern,
        name: &Ident,
        args: Option<&[PatArg]>,
        rtypes: &[DefId],
    ) -> Vec<(DefId, TPat)> {
        let n = &name.name;
        let tid = self.typed.res.type_named(p.span.file, n);
        if let Some(t) = tid {
            if rtypes.contains(&t) {
                self.typed.type_refs.insert(name.span, t);
                let ty = self.named_type_ref(t);
                if args.is_none() && self.typed.enum_info(t).is_some() {
                    return vec![(t, TPat::wild(ty))];
                }
                let tp = self.ctor_pattern(p, name, args, &ty);
                return vec![(t, tp)];
            }
        }
        let holders: Vec<DefId> = rtypes
            .iter()
            .copied()
            .filter(|&t| {
                self.typed
                    .enum_info(t)
                    .is_some_and(|e| e.variants.iter().any(|v| v.name == *n))
            })
            .collect();
        match holders.as_slice() {
            [h] => {
                let ty = self.named_type_ref(*h);
                let tp = self.ctor_pattern(p, name, args, &ty);
                vec![(*h, tp)]
            }
            [] => {
                let list = self.ticks(rtypes, "and");
                let is_error_type = tid.is_some_and(|t| {
                    self.error_type_of(&self.named_type_ref(t)).is_ok()
                        || !self.typed.types[t.0 as usize].params.is_empty()
                });
                if let (Some(t), true) = (tid, is_error_type) {
                    self.typed.type_refs.insert(name.span, t);
                    self.err(
                        Diagnostic::error(
                            name.span,
                            format!("`{n}` is never raised in this `try`"),
                        )
                        .with_note(format!("this `try` can raise {list}")),
                    );
                } else if tid.is_some() {
                    self.bad_except_pattern(p, false);
                } else {
                    self.err(
                        Diagnostic::error(
                            name.span,
                            format!("no error raised in this `try` has a case `{n}`"),
                        )
                        .with_note(format!("this `try` can raise {list}")),
                    );
                }
                Vec::new()
            }
            many => {
                let a = self.tname(many[0]);
                let b = self.tname(many[1]);
                self.err(
                    Diagnostic::error(
                        name.span,
                        format!("`{n}` is a case of both `{a}` and `{b}`"),
                    )
                    .with_note(format!(
                        "catch the type and `match` inside: `except {a} as e:`"
                    )),
                );
                Vec::new()
            }
        }
    }
}
