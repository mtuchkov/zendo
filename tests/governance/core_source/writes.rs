//! MODEL-3: the writes of the tests into the model, found in the syntax tree (B4D-11): a step of
//! the driver (`step`, `alone`, `step::run`) calls a function of zendo and writes nothing itself,
//! and `arrange` writes one path of the model. White space, a turbofish, a call as a path or a
//! call inside a macro is the same call.
use syn::visit::Visit;

/// The methods of the driver that change the model with no message.
const STEPS: [&str; 3] = ["step", "alone", "arrange"];

/// What one file of the tests does: the calls that are no allowed form, and the number of
/// `arrange` calls.
#[derive(Default)]
pub struct Writes {
    pub bad: Vec<String>,
    pub arranges: usize,
}

/// The writes of the text of one file of the tests.
pub fn of(text: &str) -> Writes {
    let mut writes = Writes::default();
    if let Ok(file) = syn::parse_file(text) {
        writes.visit_file(&file);
    }
    writes
}

/// The expression that a chain of calls, fields and `?` starts with: `zendo::f(a).b` starts with
/// `zendo::f`, and `app.state.tree` with `app`; the left side of an assignment.
fn head(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::MethodCall(m) => head(&m.receiver),
        syn::Expr::Field(f) => head(&f.base),
        syn::Expr::Call(c) => head(&c.func),
        syn::Expr::Try(t) => head(&t.expr),
        syn::Expr::Paren(p) => head(&p.expr),
        syn::Expr::Assign(a) => head(&a.left),
        other => other,
    }
}

fn starts_with(expr: &syn::Expr, name: &str) -> bool {
    matches!(head(expr), syn::Expr::Path(p) if p.path.segments.first().is_some_and(|s| s.ident == name))
}

/// An expression that holds no write of its own: no assignment and no block, also in a closure in
/// it.
fn plain(expr: &syn::Expr) -> bool {
    struct Finds(bool);
    impl<'ast> Visit<'ast> for Finds {
        fn visit_expr(&mut self, e: &'ast syn::Expr) {
            let compound = matches!(e, syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::AddAssign(_) | syn::BinOp::SubAssign(_) | syn::BinOp::MulAssign(_) | syn::BinOp::DivAssign(_) | syn::BinOp::RemAssign(_) | syn::BinOp::BitXorAssign(_) | syn::BinOp::BitAndAssign(_) | syn::BinOp::BitOrAssign(_) | syn::BinOp::ShlAssign(_) | syn::BinOp::ShrAssign(_)));
            self.0 |= compound || matches!(e, syn::Expr::Assign(_) | syn::Expr::Block(_) | syn::Expr::Unsafe(_) | syn::Expr::Macro(_));
            syn::visit::visit_expr(self, e);
        }
    }
    let mut finds = Finds(false);
    finds.visit_expr(expr);
    !finds.0
}

/// The body of a closure: a block that holds only one expression, as rustfmt writes a long body,
/// is that expression.
fn body(closure: &syn::ExprClosure) -> &syn::Expr {
    match &*closure.body {
        syn::Expr::Block(b) if b.label.is_none() && b.attrs.is_empty() => match b.block.stmts.as_slice() {
            [syn::Stmt::Expr(only, None)] => only,
            _ => &closure.body,
        },
        other => other,
    }
}

/// A step: a function of zendo, or a closure whose body is one call of zendo with no write.
fn a_step(arg: Option<&syn::Expr>) -> bool {
    match arg {
        Some(syn::Expr::Path(p)) => p.path.segments.first().is_some_and(|s| s.ident == "zendo"),
        Some(syn::Expr::Closure(c)) => starts_with(body(c), "zendo") && plain(body(c)),
        _ => false,
    }
}

/// A world: a closure of `app` whose body is one write of a path of `app`.
fn a_world(arg: Option<&syn::Expr>) -> bool {
    let Some(syn::Expr::Closure(c)) = arg else { return false };
    let syn::Expr::Assign(write) = body(c) else { return false };
    c.inputs.len() == 1 && starts_with(&write.left, "app") && plain(&write.left) && plain(&write.right)
}

impl Writes {
    fn refuse(&mut self, what: &str, name: &syn::Ident) {
        let at = name.span().start();
        self.bad.push(format!("line {}: {what} `{name}`", at.line));
    }
}

impl<'ast> Visit<'ast> for Writes {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let name = call.method.to_string();
        if STEPS.contains(&name.as_str()) {
            let arg = call.args.first();
            let allowed = call.turbofish.is_none() && call.args.len() == 1 && if name == "arrange" { a_world(arg) } else { a_step(arg) };
            self.arranges += usize::from(name == "arrange");
            if !allowed {
                self.refuse("a step or a world in another form", &call.method);
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        // `step::run(&mut core, f)`: the step is its second argument.
        if let syn::Expr::Path(p) = &*call.func {
            let names: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
            if names.ends_with(&["step".to_string(), "run".to_string()]) && !a_step(call.args.iter().nth(1)) {
                self.refuse("a step that is no call of zendo", &p.path.segments.last().unwrap().ident);
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    // A method of the driver named as a path: `Driver::arrange(&mut a, …)`, also with a qualified
    // type (`<Driver>::arrange`, `<Driver as Trait>::step`), or as a value.
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        let qualified = path.qself.is_some() || path.path.segments.len() > 1;
        if let Some(last) = path.path.segments.last().filter(|last| qualified && STEPS.contains(&last.ident.to_string().as_str())) {
            self.refuse("a step or a world as a path", &last.ident);
        }
        syn::visit::visit_expr_path(self, path);
    }

    // syn does not read the tokens of a macro: each part between its commas that is an
    // expression is read as one.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let parts = |input: syn::parse::ParseStream| {
            let mut exprs = Vec::new();
            while !input.is_empty() {
                match input.parse::<syn::Expr>() {
                    Ok(expr) => exprs.push(expr),
                    Err(_) => {
                        while !input.is_empty() && !input.peek(syn::Token![,]) {
                            input.parse::<proc_macro2::TokenTree>()?;
                        }
                    }
                }
                if !input.is_empty() {
                    input.parse::<proc_macro2::TokenTree>()?;
                }
            }
            Ok(exprs)
        };
        if let Ok(exprs) = syn::parse::Parser::parse2(parts, mac.tokens.clone()) {
            exprs.iter().for_each(|expr| self.visit_expr(expr));
        }
        syn::visit::visit_macro(self, mac);
    }
}

#[test]
fn each_form_of_a_write_into_the_model_counts() {
    // MODEL-3 (B4D-2, B4D-11): the allowed forms pass; a space before the parenthesis, a block, a
    // turbofish, a call as a path, a write in a step and a step in a macro are found.
    let code = r#"fn t(mut a: App, mut core: App) {
        a.step(|app, cmds| zendo::core::app::modes::picker_msg(app, cmds, Msg::Open));
        a.step(zendo::core::app::files::finish_write);
        zendo::core::app::step::run(&mut core, |app, cmds| zendo::core::app::tree::show(app, cmds));
        a.arrange(|app| app.state.tree = true);
        a.arrange(|app| app.agent.board_mut().turns = zendo::board::FUSE);
        a.step (|app, _| app.state.tree = true);
        a.arrange (|app| { app.state.tree = true; app.state.show_recap = true });
        a.step::<()>(|app, _| zendo::x(app));
        zendo::runtime::Driver::arrange(&mut a, |app| app.state.tree = true);
        a.alone(|app, cmds| zendo::x(app, { app.quit = true; cmds }));
        assert!(a.step(|app, _| { app.quit = true; true }), "in a macro");
        zendo::core::app::step::run(&mut core, |app, _| app.quit = true);
        a.alone(|app, cmds| zendo::x(app).into_iter().for_each(|c| cmds.push(c)));
        a.alone(|app, cmds| zendo::x(app).into_iter().for_each(|c| { app.quit = true; }));
        <zendo::runtime::Driver>::arrange(&mut a, |app| { app.state.tree = true; app.state.show_recap = true });
        <zendo::runtime::Driver as Steps>::step(&mut a, |app, _| zendo::x(app));
    }"#;
    let writes = of(code);
    let lines: Vec<&str> = writes.bad.iter().map(|b| b.split(':').next().unwrap()).collect();
    assert_eq!(lines, ["line 7", "line 8", "line 9", "line 10", "line 11", "line 12", "line 13", "line 15", "line 16", "line 17"], "{:#?}", writes.bad);
    assert_eq!(writes.arranges, 3);
}

#[test]
fn a_body_in_braces_is_the_same_step() {
    // MODEL-3, ADR 0040: rustfmt puts the body of a long closure in braces; a block that holds
    // only one expression is that expression.
    let code = "fn t(mut a: App) {\n    a.alone(|app, cmds| {\n        zendo::x(app, cmds)\n    });\n    a.arrange(|app| {\n        app.state.tree = true\n    });\n    a.step(|app, _| {\n        app.quit = true\n    });\n}\n";
    let writes = of(code);
    let lines: Vec<&str> = writes.bad.iter().map(|b| b.split(':').next().unwrap()).collect();
    assert_eq!(lines, ["line 8"], "{:#?}", writes.bad);
}
