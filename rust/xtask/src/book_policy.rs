#![forbid(unsafe_code)]

//! Source checks for Book-owned policy and the legacy progress response.

use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

use proc_macro2::Span;
use serde::Deserialize;
use syn::parse::{Parse, ParseStream};
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, Item, Lit, LitStr, Meta, Pat, Stmt, Token};

use crate::repository;

pub const SOURCE_ROOTS: &[&str] = &[
    "rust/crates/domains/accounting/src",
    "rust/crates/kernel/ledger-core/src",
    "rust/crates/kernel/ledger-services/src",
    "rust/crates/domains/automation/src",
    "rust/crates/application/automation-hands/src",
];
const PROGRESS: &str = "rust/crates/domains/accounting/src/progress.rs";
const RULES: &str = "rust/xtask/tests/fixtures/book-policy/rules.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    protected: BTreeMap<String, String>,
    default_sources: BTreeSet<String>,
    legacy: BTreeMap<String, String>,
    progress_fields: BTreeSet<String>,
}

pub struct Report {
    pub files: usize,
    pub findings: Vec<String>,
}

pub fn check(root: &Path) -> Result<Report, String> {
    let rules: Rules =
        serde_json::from_str(&read(root, RULES)?).map_err(|error| format!("{RULES}: {error}"))?;
    if rules.protected.is_empty()
        || rules.progress_fields.is_empty()
        || rules.protected.iter().any(|(value, action)| {
            value.is_empty() || value != &value.to_ascii_lowercase() || action.trim().is_empty()
        })
        || rules.legacy.values().any(|reason| reason.trim().is_empty())
    {
        return Err(format!("{RULES}: list normalized protected values, response fields, and reasons for exceptions"));
    }

    let mut report = Report {
        files: 0,
        findings: Vec::new(),
    };
    let mut unused = rules.legacy;
    let mut defaults = rules.default_sources;
    for source_root in SOURCE_ROOTS {
        let directory = root.join(source_root);
        let mut count = 0;
        for path in repository::files(&directory) {
            let path = Path::new(&path);
            let inside = path
                .strip_prefix(&directory)
                .map_err(|error| error.to_string())?;
            if path.extension().and_then(|extension| extension.to_str()) != Some("rs")
                || path.file_name().and_then(|name| name.to_str()) == Some("tests.rs")
                || inside
                    .components()
                    .any(|component| component.as_os_str() == "tests")
            {
                continue;
            }
            count += 1;
            let relative = path.strip_prefix(root).map_err(|error| error.to_string())?;
            let file = relative.to_string_lossy().replace('\\', "/");
            let syntax =
                syn::parse_file(&read(root, &file)?).map_err(|error| format!("{file}: {error}"))?;
            if !defaults.remove(&file) {
                Scanner {
                    file: &file,
                    symbols: Vec::new(),
                    protected: &rules.protected,
                    unused: &mut unused,
                    findings: &mut report.findings,
                }
                .visit_file(&syntax);
            }
        }
        if count == 0 {
            return Err(format!("{source_root}: no Rust production sources read"));
        }
        report.files += count;
    }
    report.findings.extend(
        defaults
            .into_iter()
            .map(|path| format!("{RULES}: unknown default source {path}")),
    );
    report.findings.extend(
        unused
            .into_keys()
            .map(|site| format!("{RULES}: stale exception {site}")),
    );

    let fields =
        response_fields(&read(root, PROGRESS)?).map_err(|error| format!("{PROGRESS}: {error}"))?;
    for field in fields.difference(&rules.progress_fields) {
        report.findings.push(format!("{PROGRESS}: new compatibility field {field:?}. Store a BookMeasure row for a custom measure."));
    }
    for field in rules.progress_fields.difference(&fields) {
        report.findings.push(format!("{PROGRESS}: compatibility field {field:?} is missing. Preserve it or update the published contract."));
    }
    Ok(report)
}

fn read(root: &Path, file: &str) -> Result<String, String> {
    fs::read_to_string(root.join(file)).map_err(|error| format!("{file}: {error}"))
}

fn test_only(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("cfg") && attribute.parse_args::<Meta>().is_ok_and(requires_test)
    })
}

fn requires_test(predicate: Meta) -> bool {
    match predicate {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) if list.path.is_ident("all") || list.path.is_ident("any") => {
            let Ok(items) = list
                .parse_args_with(syn::punctuated::Punctuated::<Meta, Token![,]>::parse_terminated)
            else {
                return false;
            };
            if list.path.is_ident("all") {
                items.into_iter().any(requires_test)
            } else {
                !items.is_empty() && items.into_iter().all(requires_test)
            }
        }
        _ => false,
    }
}

struct Scanner<'a> {
    file: &'a str,
    symbols: Vec<String>,
    protected: &'a BTreeMap<String, String>,
    unused: &'a mut BTreeMap<String, String>,
    findings: &'a mut Vec<String>,
}

impl Scanner<'_> {
    fn literal(&mut self, value: &Lit) {
        let Lit::Str(text) = value else { return };
        let value = text.value();
        let normalized = value.to_ascii_lowercase();
        let Some(action) = self.protected.get(&normalized) else {
            return;
        };
        let symbol = self.symbols.join("::");
        let key = format!("{}::{symbol}::{normalized}", self.file);
        if self.unused.remove(&key).is_none() {
            let span: Span = text.span();
            self.findings.push(format!(
                "{}:{}: Book-specific literal {value:?} in {symbol}. {action}",
                self.file,
                span.start().line
            ));
        }
    }

    fn expression(&mut self, value: &Expr) {
        match value {
            Expr::Lit(value) => self.literal(&value.lit),
            Expr::Group(group) => self.expression(&group.expr),
            Expr::Paren(parens) => self.expression(&parens.expr),
            Expr::Reference(reference) => self.expression(&reference.expr),
            _ => {}
        }
    }

    fn pattern(&mut self, pattern: &Pat) {
        match pattern {
            Pat::Lit(value) => self.literal(&value.lit),
            Pat::Or(branches) => branches.cases.iter().for_each(|item| self.pattern(item)),
            Pat::Paren(parens) => self.pattern(&parens.pat),
            Pat::Reference(reference) => self.pattern(&reference.pat),
            Pat::Tuple(tuple) => tuple.elems.iter().for_each(|item| self.pattern(item)),
            Pat::TupleStruct(tuple) => tuple.elems.iter().for_each(|item| self.pattern(item)),
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Scanner<'_> {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if !test_only(&item.attrs) {
            self.symbols.push(item.sig.ident.to_string());
            visit::visit_item_fn(self, item);
            self.symbols.pop();
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !test_only(&item.attrs) {
            self.symbols.push(item.ident.to_string());
            visit::visit_item_mod(self, item);
            self.symbols.pop();
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if !test_only(&item.attrs) {
            self.symbols.push(item.sig.ident.to_string());
            visit::visit_impl_item_fn(self, item);
            self.symbols.pop();
        }
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if !test_only(&item.attrs) {
            visit::visit_item_impl(self, item);
        }
    }

    fn visit_expr_binary(&mut self, expr: &'ast syn::ExprBinary) {
        if matches!(
            expr.op,
            BinOp::Eq(_) | BinOp::Ne(_) | BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_)
        ) {
            self.expression(&expr.left);
            self.expression(&expr.right);
        }
        visit::visit_expr_binary(self, expr);
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        if !test_only(&arm.attrs) {
            self.pattern(&arm.pat);
            visit::visit_arm(self, arm);
        }
    }

    fn visit_expr_let(&mut self, expr: &'ast syn::ExprLet) {
        self.pattern(&expr.pat);
        visit::visit_expr_let(self, expr);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        if !test_only(&local.attrs) {
            if let Some(init) = &local.init {
                self.expression(&init.expr);
            }
            visit::visit_local(self, local);
        }
    }

    fn visit_expr_assign(&mut self, expr: &'ast syn::ExprAssign) {
        self.expression(&expr.right);
        visit::visit_expr_assign(self, expr);
    }

    fn visit_expr_call(&mut self, expr: &'ast syn::ExprCall) {
        if let Expr::Path(path) = expr.func.as_ref() {
            if path.path.segments.last().is_some_and(|end| {
                matches!(
                    end.ident.to_string().as_str(),
                    "account_named" | "account_for_purpose" | "find_account" | "lookup"
                )
            }) {
                expr.args.iter().for_each(|arg| self.expression(arg));
            }
        }
        visit::visit_expr_call(self, expr);
    }

    fn visit_expr_method_call(&mut self, expr: &'ast syn::ExprMethodCall) {
        if matches!(
            expr.method.to_string().as_str(),
            "eq" | "ne" | "eq_ignore_ascii_case" | "get" | "lookup" | "contains" | "contains_key"
        ) {
            self.expression(&expr.receiver);
            expr.args.iter().for_each(|arg| self.expression(arg));
        }
        visit::visit_expr_method_call(self, expr);
    }

    fn visit_expr_index(&mut self, expr: &'ast syn::ExprIndex) {
        self.expression(&expr.index);
        visit::visit_expr_index(self, expr);
    }
}

struct ResponseFields(BTreeSet<String>);

impl Parse for ResponseFields {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let object;
        syn::braced!(object in input);
        let mut fields = BTreeSet::new();
        while !object.is_empty() {
            let key: LitStr = object.parse()?;
            let name = key.value();
            object.parse::<Token![:]>()?;
            if !fields.insert(name.clone()) {
                return Err(syn::Error::new(key.span(), "duplicate compatibility field"));
            }
            if object.peek(syn::token::Brace) {
                let children = object.parse::<Self>()?;
                fields.extend(
                    children
                        .0
                        .into_iter()
                        .map(|child| format!("{name}.{child}")),
                );
            } else {
                object.parse::<Expr>()?;
            }
            if !object.is_empty() {
                object.parse::<Token![,]>()?;
            }
        }
        Ok(Self(fields))
    }
}

fn response_fields(code: &str) -> Result<BTreeSet<String>, String> {
    let syntax = syn::parse_file(code).map_err(|error| error.to_string())?;
    for item in syntax.items {
        let Item::Fn(function) = item else { continue };
        if function.sig.ident != "progress" {
            continue;
        }
        if let Some(Stmt::Expr(Expr::Call(call), None)) = function.block.stmts.last() {
            if matches!(call.func.as_ref(), Expr::Path(path) if path.path.is_ident("Ok"))
                && call.args.len() == 1
            {
                if let Some(Expr::Macro(expression)) = call.args.first() {
                    if expression.mac.path.is_ident("json") {
                        return syn::parse2::<ResponseFields>(expression.mac.tokens.clone())
                            .map(|fields| fields.0)
                            .map_err(|error| error.to_string());
                    }
                }
            }
        }
    }
    Err("could not identify the progress compatibility response".to_string())
}
