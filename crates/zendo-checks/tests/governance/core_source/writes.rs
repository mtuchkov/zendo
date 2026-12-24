//! MODEL-3: the writes of the tests into the model, found in the syntax tree (B4D-11): a step of
//! the driver (`step`, `alone`, `step::run`) calls a function of zendo and writes nothing itself,
//! and `arrange` writes one path of the model. White space, a turbofish, a call as a path or a
//! call inside a macro is the same call. Outside an inline module, where only a path that starts
//! with `zendo` counts, a name of zendo is a name that a `use zendo::…` item at the top of the
//! file brings, and that nothing else in the file declares or binds; a path that starts with
//! `zendo` is of zendo when nothing in the file is named `zendo` (issue #304).
use std::collections::BTreeSet;

use proc_macro2::{Spacing, TokenStream, TokenTree};

use std::mem;
use syn::parse::{ParseStream, Parser};
use syn::visit;
use syn::visit::Visit;

/// The methods of the driver that change the model with no message.
const STEPS: [&str; 3] = ["step", "alone", "arrange"];

/// What one file of the tests does: the calls that are no allowed form, and the number of
/// `arrange` calls.
#[derive(Default)]
pub struct Writes {
    pub bad: Vec<String>,
    pub arranges: usize,
    /// The names of zendo of the module around the call.
    zendo: BTreeSet<String>,
    /// The names that the `use` items of zendo at the top of the file bring.
    imported: BTreeSet<String>,
    /// The names of zendo of the file, outside an inline module.
    of_file: BTreeSet<String>,
}

/// The writes of the text of one file of the tests.
pub fn of(text: &str) -> Writes {
    let mut writes = Writes::default();
    if let Ok(file) = syn::parse_file(text) {
        (writes.zendo, writes.imported) = names_of_zendo(&file);
        writes.of_file = writes.zendo.clone();
        writes.visit_file(&file);
    }
    writes
}

/// The names that a `use` item of zendo brings: `use zendo::a::b;`, `use zendo::a::{self, c as d};`
/// and `use zendo as z;`.
struct Names(BTreeSet<String>);

impl Names {
    fn tree(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.tree(prefix, &p.tree);
                prefix.pop();
            }
            syn::UseTree::Name(n) if n.ident == "self" => self.0.extend(prefix.last().cloned()),
            syn::UseTree::Name(n) => {
                self.0.insert(n.ident.to_string());
            }
            syn::UseTree::Rename(r) => {
                self.0.insert(r.rename.to_string());
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
            syn::UseTree::Glob(_) => {}
        }
    }
}

/// Whether the use tree `tree`, at the top of a `use` item, starts with `zendo`.
fn of_zendo(tree: &syn::UseTree) -> bool {
    match tree {
        syn::UseTree::Path(p) => p.ident == "zendo",
        syn::UseTree::Name(n) => n.ident == "zendo",
        syn::UseTree::Rename(r) => r.ident == "zendo",
        syn::UseTree::Group(_) | syn::UseTree::Glob(_) => false,
    }
}

/// The names of zendo of `file`: `zendo`, and each name that a `use` item of zendo at the top of
/// the file brings, also in a group (`use {zendo::a::b, c::d};`), when nothing else in the file
/// declares or binds it (`Declared`); and each name that those `use` items bring.
fn names_of_zendo(file: &syn::File) -> (BTreeSet<String>, BTreeSet<String>) {
    fn split(tree: &syn::UseTree, names: &mut Names, declared: &mut Declared) {
        match tree {
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| split(item, names, declared)),
            zendo if of_zendo(zendo) => names.tree(&mut Vec::new(), zendo),
            other => declared.use_tree(other),
        }
    }
    let mut names = Names(BTreeSet::from(["zendo".to_string()]));
    let mut declared = Declared::default();
    for item in &file.items {
        match item {
            syn::Item::Use(used) => split(&used.tree, &mut names, &mut declared),
            other => declared.visit_item(other),
        }
    }
    (names.0.difference(&declared.0).cloned().collect(), names.0)
}

/// Each name that a file declares or binds, other than by a `use` item of zendo at its top, in
/// any scope and any namespace: the items, also the methods and the foreign items, the names of
/// the other `use` items, the bindings of the patterns, the generic parameters, and
/// `extern crate`; in the tokens of a macro, the names that `Declared::tokens` finds and each name
/// that stands alone as an argument.
#[derive(Default)]
struct Declared(BTreeSet<String>);

impl Declared {
    fn add(&mut self, name: &syn::Ident) {
        self.0.insert(name.to_string());
    }

    fn use_tree(&mut self, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => self.use_tree(&p.tree),
            syn::UseTree::Name(n) => self.add(&n.ident),
            syn::UseTree::Rename(r) => self.add(&r.rename),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.use_tree(item)),
            syn::UseTree::Glob(_) => {}
        }
    }

    /// The names in the tokens of a macro: a name after a keyword of an item, after `let` or
    /// after `as`; a name before a single `=`, a single `:` or `in`; each name of a `use … ;`;
    /// and a name that is a whole argument of a macro in the tokens (`bind!(helper)`).
    fn tokens(&mut self, stream: TokenStream) {
        let tokens: Vec<TokenTree> = stream.into_iter().collect();
        let mut in_use = false;
        for (at, token) in tokens.iter().enumerate() {
            let called = at >= 2
                && matches!(&tokens[at - 1], TokenTree::Punct(p) if p.as_char() == '!')
                && matches!(&tokens[at - 2], TokenTree::Ident(_));
            match token {
                TokenTree::Group(group) => {
                    if called {
                        self.arguments(&group.stream().into_iter().collect::<Vec<_>>());
                    }
                    if in_use {
                        self.every_name(group.stream());
                    }
                    self.tokens(group.stream());
                }
                TokenTree::Ident(word) if word == "use" => in_use = true,
                TokenTree::Ident(word) if KEYWORDS.contains(&word.to_string().as_str()) => {
                    let name = tokens[at + 1..]
                        .iter()
                        .find(|t| !matches!(t, TokenTree::Ident(w) if w == "mut"));
                    if let Some(TokenTree::Ident(name)) = name {
                        self.add(name);
                    }
                }
                TokenTree::Ident(name) if in_use || binds(tokens.get(at + 1)) => self.add(name),
                TokenTree::Punct(p) if p.as_char() == ';' => in_use = false,
                _ => {}
            }
        }
    }

    /// Each name in `stream` and in its groups.
    fn every_name(&mut self, stream: TokenStream) {
        for token in stream {
            match token {
                TokenTree::Ident(name) => self.add(&name),
                TokenTree::Group(group) => self.every_name(group.stream()),
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }

    /// Each argument of `tokens`, between commas or semicolons, that is one name.
    fn arguments(&mut self, tokens: &[TokenTree]) {
        let parts = tokens.split(
            |t| matches!(t, TokenTree::Punct(p) if p.as_char() == ',' || p.as_char() == ';'),
        );
        for part in parts {
            if let [TokenTree::Ident(name)] = part {
                self.add(name);
            }
        }
    }
}

/// The keywords after which a macro declares or binds a name.
const KEYWORDS: [&str; 11] = [
    "fn", "const", "static", "struct", "enum", "union", "type", "trait", "mod", "let", "as",
];

/// Whether a name before the token `next` is bound in a macro: before a single `=` (not `==` or
/// `=>`), a single `:` (not `::`), or `in`.
fn binds(next: Option<&TokenTree>) -> bool {
    let single = |c: char| matches!(next, Some(TokenTree::Punct(p)) if p.as_char() == c && p.spacing() == Spacing::Alone);
    single('=') || single(':') || matches!(next, Some(TokenTree::Ident(word)) if word == "in")
}

impl<'ast> Visit<'ast> for Declared {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let name = match item {
            syn::Item::Fn(i) => Some(&i.sig.ident),
            syn::Item::Const(i) => Some(&i.ident),
            syn::Item::Static(i) => Some(&i.ident),
            syn::Item::Struct(i) => Some(&i.ident),
            syn::Item::Enum(i) => Some(&i.ident),
            syn::Item::Union(i) => Some(&i.ident),
            syn::Item::Type(i) => Some(&i.ident),
            syn::Item::Trait(i) => Some(&i.ident),
            syn::Item::TraitAlias(i) => Some(&i.ident),
            syn::Item::Mod(i) => Some(&i.ident),
            syn::Item::Macro(i) => i.ident.as_ref(),
            syn::Item::ExternCrate(i) => Some(i.rename.as_ref().map_or(&i.ident, |(_, r)| r)),
            syn::Item::Use(u) => {
                self.use_tree(&u.tree);
                None
            }
            _ => None,
        };
        if let Some(name) = name {
            self.add(name);
        }
        visit::visit_item(self, item);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.add(&f.sig.ident);
        visit::visit_impl_item_fn(self, f);
    }

    fn visit_foreign_item(&mut self, item: &'ast syn::ForeignItem) {
        match item {
            syn::ForeignItem::Fn(f) => self.add(&f.sig.ident),
            syn::ForeignItem::Static(i) => self.add(&i.ident),
            syn::ForeignItem::Type(i) => self.add(&i.ident),
            _ => {}
        }
        visit::visit_foreign_item(self, item);
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.add(&f.sig.ident);
        visit::visit_trait_item_fn(self, f);
    }

    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        self.add(&pat.ident);
        visit::visit_pat_ident(self, pat);
    }

    fn visit_generic_param(&mut self, param: &'ast syn::GenericParam) {
        match param {
            syn::GenericParam::Type(t) => self.add(&t.ident),
            syn::GenericParam::Const(c) => self.add(&c.ident),
            syn::GenericParam::Lifetime(_) => {}
        }
        visit::visit_generic_param(self, param);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.arguments(&mac.tokens.clone().into_iter().collect::<Vec<_>>());
        self.tokens(mac.tokens.clone());
        macro_exprs(mac)
            .iter()
            .for_each(|expr| self.visit_expr(expr));
    }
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
            self.0 |= compound
                || matches!(
                    e,
                    syn::Expr::Assign(_)
                        | syn::Expr::Block(_)
                        | syn::Expr::Unsafe(_)
                        | syn::Expr::Macro(_)
                );
            visit::visit_expr(self, e);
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
        syn::Expr::Block(b) if b.label.is_none() && b.attrs.is_empty() => {
            match b.block.stmts.as_slice() {
                [syn::Stmt::Expr(only, None)] => only,
                _ => &closure.body,
            }
        }
        other => other,
    }
}

/// What a step is: a function of zendo, or a closure whose body is one call of zendo with no
/// write (`Of`); another form (`Form`); or a path whose first name is no name of zendo (`Name`).
enum Step {
    Of,
    Form,
    Name(String),
}

/// The step `arg`, whose path is of zendo when its first name is one of `zendo`.
fn a_step(arg: Option<&syn::Expr>, zendo: &BTreeSet<String>) -> Step {
    let named = |path: &syn::Path| match path.segments.first().map(|s| s.ident.to_string()) {
        Some(first) if zendo.contains(&first) => Step::Of,
        Some(first) => Step::Name(first),
        None => Step::Form,
    };
    match arg {
        Some(syn::Expr::Path(p)) => named(&p.path),
        Some(syn::Expr::Closure(c)) => match head(body(c)) {
            syn::Expr::Path(p) if plain(body(c)) => named(&p.path),
            _ => Step::Form,
        },
        _ => Step::Form,
    }
}

/// The expressions of the arguments of a macro: each part between its commas that parses as one.
fn macro_exprs(mac: &syn::Macro) -> Vec<syn::Expr> {
    let parts = |input: ParseStream| {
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
    Parser::parse2(parts, mac.tokens.clone()).unwrap_or_default()
}

/// A world: a closure of `app` whose body is one write of a path of `app`.
fn a_world(arg: Option<&syn::Expr>) -> bool {
    let Some(syn::Expr::Closure(c)) = arg else {
        return false;
    };
    let syn::Expr::Assign(write) = body(c) else {
        return false;
    };
    c.inputs.len() == 1
        && starts_with(&write.left, "app")
        && plain(&write.left)
        && plain(&write.right)
}

impl Writes {
    fn refuse(&mut self, what: &str, name: &syn::Ident) {
        let at = name.span().start();
        self.bad.push(format!("line {}: {what} `{name}`", at.line));
    }

    /// Refuses the step `step` of the call `name` unless it is of zendo; `form` tells another
    /// form.
    fn check(&mut self, step: Step, form: &str, name: &syn::Ident) {
        match step {
            Step::Of => {}
            Step::Form => self.refuse(form, name),
            Step::Name(first) if self.of_file.contains(&first) => self.refuse(&format!("a step whose first name `{first}` an inline module does not see: it sees no `use` of the file, at"), name),
            Step::Name(first) if self.imported.contains(&first) => self.refuse(&format!("a step whose first name `{first}` the file binds elsewhere, at"), name),
            Step::Name(first) => self.refuse(&format!("a step whose first name `{first}` no `use zendo::…` at the top of the file brings, at"), name),
        }
    }
}

impl<'ast> Visit<'ast> for Writes {
    /// An inline module sees no `use` item of the file: only `zendo` is a name of zendo in it.
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        let inner = self
            .zendo
            .iter()
            .filter(|name| *name == "zendo")
            .cloned()
            .collect();
        let outer = mem::replace(&mut self.zendo, inner);
        visit::visit_item_mod(self, module);
        self.zendo = outer;
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let name = call.method.to_string();
        if STEPS.contains(&name.as_str()) {
            let arg = call.args.first();
            let single = call.turbofish.is_none() && call.args.len() == 1;
            let form = "a step or a world in another form";
            self.arranges += usize::from(name == "arrange");
            match () {
                () if !single => self.refuse(form, &call.method),
                () if name == "arrange" => {
                    if !a_world(arg) {
                        self.refuse(form, &call.method);
                    }
                }
                () => self.check(a_step(arg, &self.zendo), form, &call.method),
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        // `step::run(&mut core, f)`: the step is its second argument.
        if let syn::Expr::Path(p) = &*call.func {
            let names: Vec<String> = p
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if names.ends_with(&["step".to_string(), "run".to_string()]) {
                let step = a_step(call.args.iter().nth(1), &self.zendo);
                self.check(
                    step,
                    "a step that is no call of zendo",
                    &p.path.segments.last().unwrap().ident,
                );
            }
        }
        visit::visit_expr_call(self, call);
    }

    // A method of the driver named as a path: `Driver::arrange(&mut a, …)`, also with a qualified
    // type (`<Driver>::arrange`, `<Driver as Trait>::step`), or as a value.
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        let qualified = path.qself.is_some() || path.path.segments.len() > 1;
        if let Some(last) = path
            .path
            .segments
            .last()
            .filter(|last| qualified && STEPS.contains(&last.ident.to_string().as_str()))
        {
            self.refuse("a step or a world as a path", &last.ident);
        }
        visit::visit_expr_path(self, path);
    }

    // syn does not read the tokens of a macro: each part between its commas that is an
    // expression is read as one.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macro_exprs(mac)
            .iter()
            .for_each(|expr| self.visit_expr(expr));
        visit::visit_macro(self, mac);
    }
}

#[test]
fn each_form_of_a_write_into_the_model_counts() {
    // MODEL-3 (B4D-2, B4D-11): the allowed forms pass; a space before the parenthesis, a block, a
    // turbofish, a call as a path, a write in a step and a step in a macro are found.
    let code = r#"fn t(mut a: App, mut core: App) {
        a.step(|app, cmds| zendo::core::app::modes::look_msg(app, cmds, look::Msg::open()));
        a.step(zendo::core::app::files::finish_write);
        zendo::core::app::step::run(&mut core, |app, cmds| zendo::core::app::tree::show(app, cmds));
        a.arrange(|app| app.state.tree = true);
        a.arrange(|app| app.agent.board_mut().turns = zendo::board::FUSE);
        a.step (|app, _| app.state.tree = true);
        a.arrange (|app| { app.state.tree = true; app.state.show_recap = true });
        a.step::<()>(|app, _| zendo::x(app));
        zendo::runtime::platform::Driver::arrange(&mut a, |app| app.state.tree = true);
        a.alone(|app, cmds| zendo::x(app, { app.quit = true; cmds }));
        assert!(a.step(|app, _| { app.quit = true; true }), "in a macro");
        zendo::core::app::step::run(&mut core, |app, _| app.quit = true);
        a.alone(|app, cmds| zendo::x(app).into_iter().for_each(|c| cmds.push(c)));
        a.alone(|app, cmds| zendo::x(app).into_iter().for_each(|c| { app.quit = true; }));
        <zendo::runtime::platform::Driver>::arrange(&mut a, |app| { app.state.tree = true; app.state.show_recap = true });
        <zendo::runtime::platform::Driver as Steps>::step(&mut a, |app, _| zendo::x(app));
    }"#;
    let writes = of(code);
    let lines: Vec<&str> = writes
        .bad
        .iter()
        .map(|b| b.split(':').next().unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            "line 7", "line 8", "line 9", "line 10", "line 11", "line 12", "line 13", "line 15",
            "line 16", "line 17"
        ],
        "{:#?}",
        writes.bad
    );
    assert_eq!(writes.arranges, 3);
}

/// The `use` items of zendo at the top of each fixture of the names of zendo.
const USES: &str = "use zendo::core::app::{fit, helper, show, files::finish_write};\nuse zendo::core::{app, editor, x};\n";

/// The steps of `cases` that pass, each after `USES` in a file of its own.
fn passing<'a>(cases: &[&'a str]) -> Vec<&'a str> {
    cases
        .iter()
        .filter(|case| of(&format!("{USES}{case}")).bad.is_empty())
        .copied()
        .collect()
}

#[test]
fn a_name_of_zendo_bound_anywhere_in_the_file_is_no_step() {
    // MODEL-3, issue #304: a name that a `use` of zendo at the top of the file brings is no name
    // of zendo when anything else in the file declares or binds it, in any scope and any
    // namespace, also in the tokens of a macro; nor is a name that only a `use` in a function
    // brings, nor a name in an inline module, which sees no `use` of the file.
    let refused = [
        "fn t(mut a: App) { a.step(|app, _| app.docs.reset()); }",
        "fn t(mut a: App) { let editor = 1; a.step(editor); }",
        "fn t(mut a: App) { assert_eq!(a.step(|app, _| app.docs.reset()), ()); }",
        "fn t(mut a: App) { fn helper(core: &mut App) {} a.step(helper); }",
        "fn t(mut a: App) { use other::fit; a.step(fit::draw); }",
        "fn t(mut a: App) { mod fit {} a.step(fit::draw); }",
        "trait T { fn t(mut a: App) { let editor = 1; a.step(editor); } }",
        "fn t(mut a: App) { let zendo = 1; a.step(zendo::core::app::show); }",
        "use other::zendo;\nfn t(mut a: App) { a.step(zendo::core::app::show); }",
        "fn t(mut a: App) { use zendo::core::app::open; a.step(open); }",
        "fn t(mut a: App) { use zendo as z; a.step(z::core::app::show); }",
        "fn app(core: &mut App) {}\nfn t(mut a: App) { a.step(app); }",
        "use other::x;\nfn t(mut a: App) { a.step(x); }",
        "fn t(mut a: App) { { use zendo::core::app::open; } a.step(open); }",
        "fn t() { const editor: u8 = 1; fn inner(mut a: App) { a.step(editor); } }",
        "fn t<app: Steps>(mut a: App) { a.step(app::show); }",
        "impl<fit> S<fit> { fn t(mut a: App) { a.step(fit::draw); } }",
        "fn t(mut a: App) { bind!(helper); a.step(helper); }",
        "macro_rules! make { () => { fn fit() {} } }\nfn t(mut a: App) { a.step(fit::draw); }",
        "extern crate other as editor;\nfn t(mut a: App) { a.step(editor); }",
        "fn t(mut a: App, v: Vec<u8>) { for editor in v {} a.step(editor); }",
        "fn t(mut a: App, v: Option<u8>) { if let Some(x) = v {} a.step(x); }",
        "impl S { fn helper(&self) {} }\nfn t(mut a: App) { a.step(helper); }",
        "static editor: u8 = 1;\nfn t(mut a: App) { a.step(editor); }",
        "struct editor;\nfn t(mut a: App) { a.step(editor); }",
        "enum editor {}\nfn t(mut a: App) { a.step(editor); }",
        "union editor { x: u8 }\nfn t(mut a: App) { a.step(editor); }",
        "type editor = u8;\nfn t(mut a: App) { a.step(editor); }",
        "trait editor {}\nfn t(mut a: App) { a.step(editor); }",
        "trait editor = Clone;\nfn t(mut a: App) { a.step(editor); }",
        "macro_rules! editor { () => {} }\nfn t(mut a: App) { a.step(editor); }",
        "trait T { fn helper(); }\nfn t(mut a: App) { a.step(helper); }",
        "fn t<const editor: usize>(mut a: App) { a.step(editor); }",
        "fn t(mut a: App) { run!(@ let editor;); a.step(editor); }",
        "fn t(mut a: App) { run!(@ let mut editor;); a.step(editor); }",
        "fn t(mut a: App) { bind!(1; editor); a.step(editor); }",
        "fn t(mut a: App) { bind!(show = 1); a.step(show); }",
        "fn t(mut a: App) { make!(show: u8); a.step(show); }",
        "fn t(mut a: App) { each!(show in 0..1); a.step(show); }",
        "fn t(mut a: App) { emit!(extern crate other as show); a.step(show); }",
        "fn t(mut a: App) { emit!(use other::{x, show};); a.step(show); }",
        "mod inner { fn t(mut a: App) { a.step(fit::draw); } }",
        "extern \"C\" { fn helper(); static editor: u8; }\nfn t(mut a: App) { a.step(helper); }",
        "extern \"C\" { static editor: u8; }\nfn t(mut a: App) { a.step(editor); }",
    ];
    assert!(
        passing(&refused).is_empty(),
        "these steps pass: {:#?}",
        passing(&refused)
    );
}

#[test]
fn a_name_of_zendo_that_nothing_else_binds_is_a_step() {
    // MODEL-3, issue #304: a name of a `use` of zendo at the top of the file, also with `as`, and
    // a path that starts with `zendo`, are of zendo when nothing else in the file declares or
    // binds them.
    let passed = [
        "fn t(mut a: App) { a.step(finish_write); }",
        "fn t(mut a: App) { a.step(|core, c| app::show(core, c)); }",
        "fn t(mut a: App) { a.step(|core, c| fit::draw(core, c)); }",
        "fn t(mut a: App) { a.step(zendo::core::app::show); }",
        "fn t(mut a: App) { assert!(a.step(finish_write)); }",
        "use zendo as z;\nfn t(mut a: App) { a.step(z::core::app::show); }",
        "mod inner { fn t(mut a: App) { a.step(zendo::core::app::show); } }",
        "use {zendo::core::app::open, other::y};\nfn t(mut a: App) { a.step(open); }",
    ];
    let refused: Vec<&str> = passed
        .iter()
        .filter(|case| !passing(&[case]).contains(case))
        .copied()
        .collect();
    assert!(refused.is_empty(), "these steps are refused: {refused:#?}");
}

#[test]
fn a_refusal_names_the_first_name_of_the_step() {
    // MODEL-3, issue #304: a refused step names its first name, and says whether the file binds it
    // elsewhere or no `use` of zendo at the top of the file brings it.
    let bound = of(&format!(
        "{USES}fn t(mut a: App) {{ let editor = 1; a.step(editor); }}"
    ));
    assert!(
        bound
            .bad
            .iter()
            .any(|b| b.contains("first name `editor` the file binds elsewhere")),
        "{:?}",
        bound.bad
    );
    let foreign = of(&format!(
        "{USES}fn t(mut a: App) {{ a.step(other::draw); }}"
    ));
    assert!(
        foreign
            .bad
            .iter()
            .any(|b| b
                .contains("first name `other` no `use zendo::…` at the top of the file brings")),
        "{:?}",
        foreign.bad
    );
    let inner = of(&format!(
        "{USES}mod inner {{ fn t(mut a: App) {{ a.step(fit::draw); }} }}"
    ));
    assert!(
        inner.bad.iter().any(|b| b.contains(
            "first name `fit` an inline module does not see: it sees no `use` of the file"
        )),
        "{:?}",
        inner.bad
    );
}

#[test]
fn a_body_in_braces_is_the_same_step() {
    // MODEL-3, ADR 0040: rustfmt puts the body of a long closure in braces; a block that holds
    // only one expression is that expression.
    let code = "fn t(mut a: App) {\n    a.alone(|app, cmds| {\n        zendo::x(app, cmds)\n    });\n    a.arrange(|app| {\n        app.state.tree = true\n    });\n    a.step(|app, _| {\n        app.quit = true\n    });\n}\n";
    let writes = of(code);
    let lines: Vec<&str> = writes
        .bad
        .iter()
        .map(|b| b.split(':').next().unwrap())
        .collect();
    assert_eq!(lines, ["line 8"], "{:#?}", writes.bad);
}
