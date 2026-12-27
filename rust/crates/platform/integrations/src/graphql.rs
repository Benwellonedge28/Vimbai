#![forbid(unsafe_code)]
//! graphql-service: one POST body carrying a query, answered field by field from the caller's Book.
//!
//! Every field is one or more requests to the engine's own addresses, made as the caller. So a person sees here what they
//! may see there, a posting passes the same checks, and there is one set of figures. Until 2026-12-27 this door answered
//! fixed sample rows, ignored its filters, and said that a change had succeeded without making it.
//!
//! * a filter is applied, and an argument or a field this door does not have is refused by name;
//! * a figure no record holds is null: a bank's transactions carry no fraud score;
//! * a change answers the id of the record that was changed, or an error. `create_transaction` is refused, because no part
//!   of the engine keeps the kind of record it described;
//! * a journal entry has to balance exactly. Without a status it is kept as a draft, as at the ledger's own address, and
//!   the answer says so;
//! * the rates are the Book's own. `exchange_rate` and `currencies` answer null for a pair the Book has no rate for, and
//!   `convert_currency` refuses it.
//!
//! Fragments and aliases are refused by name rather than answered wrongly, so a client cannot be handed a figure under a
//! name it did not ask for. A query is bounded in depth and in the number of fields it asks for at once.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use serde_json::{json, Map, Value};

use vimbai_common::dates;
use vimbai_common::{clock, Money};
use vimbai_store::read::{field as text_of, or_default};
use vimbai_store::StoreError;

/// One request to an address of the engine.
pub struct Call {
    pub method: &'static str,
    /// The parts of the address, each as written. Whoever carries the request escapes them.
    pub path: Vec<String>,
    pub query: Vec<(&'static str, String)>,
    pub body: Value,
}

/// What the engine answers one day.
pub type Answered<'a> = Pin<Box<dyn Future<Output = Result<Value, String>> + Send + 'a>>;

/// The engine, asked as the caller of this door.
pub trait Engine: Sync {
    /// Make one request. A refusal comes back as its reason.
    fn call(&self, call: Call) -> Answered<'_>;

    /// The rate from one currency to another. Nothing when the Book has none.
    fn rate(&self, from: &str, to: &str) -> Result<Option<Money>, String>;
}

/// How deep a query may go, and how many fields it may ask for at its first level.
const DEEPEST: usize = 16;
const MOST_FIELDS: usize = 20;

/// `POST /graphql`: read one operation and answer it.
pub async fn graphql_request(payload: &Value, engine: &dyn Engine) -> Result<Value, StoreError> {
    let query = payload
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if query.trim().is_empty() {
        return Err(StoreError::Invalid("a query is required".into()));
    }
    let variables = payload
        .get("variables")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let operation = match Operation::read(query, &variables) {
        Ok(operation) => operation,
        // a query that cannot be read is answered with an error beside it, as the shipped door did
        Err(said) => return Ok(json!({"data": Value::Null, "errors": [{"message": said}]})),
    };

    let mut data = Map::new();
    let mut errors: Vec<Value> = Vec::new();
    // one after the other, so that changes are made in the order they were asked for
    for field in &operation.fields {
        let answered = match operation.kind.as_str() {
            "mutation" => mutation(field, engine).await,
            _ => query_field(field, engine).await,
        };
        match answered.and_then(|(value, type_name)| project(&value, field, type_name)) {
            Ok(value) => {
                data.insert(field.name.clone(), value);
            }
            Err(said) => errors.push(json!({"message": said, "path": [field.name.clone()]})),
        }
    }

    let mut answer = Map::new();
    answer.insert("data".to_string(), Value::Object(data));
    if !errors.is_empty() {
        answer.insert("errors".to_string(), Value::Array(errors));
    }
    Ok(Value::Object(answer))
}

// ---------------------------------------------------------------------------
// Reading the operation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Field {
    name: String,
    arguments: Map<String, Value>,
    children: Vec<Field>,
}

impl Field {
    fn argued(&self, name: &str) -> Option<&Value> {
        self.arguments.get(name)
    }

    fn named(&self, name: &str) -> String {
        self.argued(name)
            .map(|value| match value {
                Value::String(written) => written.clone(),
                other => other.to_string(),
            })
            .unwrap_or_default()
    }

    /// Refuse an argument this field does not take, so a filter is never passed over in silence.
    fn takes(&self, known: &[&str]) -> Result<(), String> {
        match self
            .arguments
            .keys()
            .find(|key| !known.contains(&key.as_str()))
        {
            Some(key) => Err(format!(
                "the field {} does not take the argument {key}",
                self.name
            )),
            None => Ok(()),
        }
    }

    /// The id of one record, fit to stand in an address.
    fn id(&self) -> Result<String, String> {
        let id = self.named("id");
        if id.trim().is_empty() || id == "null" || id == "." || id == ".." {
            return Err(format!("the field {} needs an id", self.name));
        }
        Ok(id)
    }

    /// How many rows were asked for; all of them when no limit was named.
    fn limit(&self) -> Result<usize, String> {
        match self.argued("limit") {
            None | Some(Value::Null) => Ok(usize::MAX),
            Some(value) => value
                .as_u64()
                .and_then(|limit| usize::try_from(limit).ok())
                .ok_or_else(|| "limit is a whole number".to_string()),
        }
    }

    fn asks_for(&self, name: &str) -> bool {
        self.children.iter().any(|child| child.name == name)
    }
}

struct Operation {
    kind: String,
    fields: Vec<Field>,
}

struct Cursor<'a> {
    text: &'a [u8],
    at: usize,
    depth: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text: text.as_bytes(),
            at: 0,
            depth: 0,
        }
    }

    fn rest(&self) -> &str {
        std::str::from_utf8(&self.text[self.at..]).unwrap_or_default()
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn skip_ignored(&mut self) {
        loop {
            match self.peek() {
                Some(byte) if byte.is_ascii_whitespace() || byte == b',' => self.at += 1,
                // a comment runs to the end of the line
                Some(b'#') => {
                    while let Some(byte) = self.peek() {
                        self.at += 1;
                        if byte == b'\n' {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }

    /// Go one level down. A query that goes too deep is refused before it can use up the stack.
    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > DEEPEST {
            return Err(format!("a query may go {DEEPEST} levels deep"));
        }
        Ok(())
    }

    fn take_if(&mut self, wanted: u8) -> bool {
        self.skip_ignored();
        if self.peek() == Some(wanted) {
            self.at += 1;
            return true;
        }
        false
    }

    fn expect(&mut self, wanted: u8, said: &str) -> Result<(), String> {
        if self.take_if(wanted) {
            return Ok(());
        }
        Err(format!("{said} (at {})", self.rest()))
    }

    fn name(&mut self) -> Result<String, String> {
        self.skip_ignored();
        let start = self.at;
        while let Some(byte) = self.peek() {
            if byte.is_ascii_alphanumeric() || byte == b'_' {
                self.at += 1;
            } else {
                break;
            }
        }
        if start == self.at {
            return Err(format!("a name was expected (at {})", self.rest()));
        }
        Ok(String::from_utf8_lossy(&self.text[start..self.at]).into_owned())
    }

    /// A selection set: the fields between a pair of braces.
    fn selection(&mut self) -> Result<Vec<Field>, String> {
        self.expect(b'{', "a selection was expected")?;
        self.deeper()?;
        let mut fields = Vec::new();
        loop {
            self.skip_ignored();
            if self.take_if(b'}') {
                self.depth -= 1;
                return Ok(fields);
            }
            if self.rest().starts_with("...") {
                return Err(
                    "fragments are not supported by this door; ask for the fields directly".into(),
                );
            }
            fields.push(self.field()?);
        }
    }

    fn field(&mut self) -> Result<Field, String> {
        let name = self.name()?;
        // an alias would answer a figure under a name the client chose; refused rather than guessed at
        if self.rest().trim_start().starts_with(':') {
            return Err(
                "aliases are not supported by this door; ask for the field by its own name".into(),
            );
        }
        let mut arguments = Map::new();
        if self.take_if(b'(') {
            loop {
                self.skip_ignored();
                if self.take_if(b')') {
                    break;
                }
                let argument = self.name()?;
                self.expect(b':', "an argument needs a value")?;
                let value = self.value()?;
                arguments.insert(argument, value);
            }
        }
        let children = if self.rest().trim_start().starts_with('{') {
            self.selection()?
        } else {
            Vec::new()
        };
        Ok(Field {
            name,
            arguments,
            children,
        })
    }

    fn value(&mut self) -> Result<Value, String> {
        self.skip_ignored();
        match self.peek() {
            Some(b'$') => {
                self.at += 1;
                let named = self.name()?;
                Err(format!(
                    "the variable ${named} was used but this door reads arguments as written; send the value in the query"
                ))
            }
            Some(b'"') => self.string(),
            Some(b'[') => {
                self.at += 1;
                self.deeper()?;
                let mut items = Vec::new();
                loop {
                    self.skip_ignored();
                    if self.take_if(b']') {
                        self.depth -= 1;
                        return Ok(Value::Array(items));
                    }
                    items.push(self.value()?);
                }
            }
            Some(b'{') => {
                self.at += 1;
                self.deeper()?;
                let mut held = Map::new();
                loop {
                    self.skip_ignored();
                    if self.take_if(b'}') {
                        self.depth -= 1;
                        return Ok(Value::Object(held));
                    }
                    let key = self.name()?;
                    self.expect(b':', "a field needs a value")?;
                    held.insert(key, self.value()?);
                }
            }
            Some(byte) if byte.is_ascii_digit() || byte == b'-' => {
                let start = self.at;
                while let Some(byte) = self.peek() {
                    if byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'+' | b'e' | b'E') {
                        self.at += 1;
                    } else {
                        break;
                    }
                }
                let written = String::from_utf8_lossy(&self.text[start..self.at]).into_owned();
                Ok(match written.parse::<i64>() {
                    Ok(whole) => json!(whole),
                    Err(_) => {
                        let exact = Money::parse(&written)
                            .map_err(|_| format!("{written} is not a number"))?;
                        // one that JSON would change is passed on as the text it was written as
                        match serde_json::from_str::<serde_json::Number>(&written) {
                            Ok(number) if Money::from_number(&number).as_ref() == Ok(&exact) => {
                                Value::Number(number)
                            }
                            _ => json!(written),
                        }
                    }
                })
            }
            _ => {
                let written = self.name()?;
                Ok(match written.as_str() {
                    "true" => json!(true),
                    "false" => json!(false),
                    "null" => Value::Null,
                    // an enum name, which is carried as the text it was written as
                    other => json!(other),
                })
            }
        }
    }

    fn string(&mut self) -> Result<Value, String> {
        self.at += 1;
        // gathered as bytes: a letter outside plain English is more than one of them
        let mut written: Vec<u8> = Vec::new();
        loop {
            let Some(byte) = self.peek() else {
                return Err("a string was never closed".into());
            };
            self.at += 1;
            match byte {
                b'"' => {
                    return String::from_utf8(written)
                        .map(Value::String)
                        .map_err(|_| "a string could not be read".to_string())
                }
                b'\\' => {
                    let Some(escape) = self.peek() else {
                        return Err("a string ended inside an escape".into());
                    };
                    self.at += 1;
                    match escape {
                        b'n' => written.push(b'\n'),
                        b't' => written.push(b'\t'),
                        b'r' => written.push(b'\r'),
                        b'b' => written.push(8),
                        b'f' => written.push(12),
                        b'u' => {
                            let letter = self.escaped_letter()?;
                            written.extend_from_slice(letter.to_string().as_bytes());
                        }
                        b'"' | b'\\' | b'/' => written.push(escape),
                        _ => return Err("a string holds an escape that is not known".into()),
                    }
                }
                other => written.push(other),
            }
        }
    }

    /// The four digits after `\u`, and the four of the second half when the letter needs two.
    fn escaped_letter(&mut self) -> Result<char, String> {
        let unread = || "a string holds a letter that cannot be read".to_string();
        let four = |cursor: &mut Self| -> Result<u32, String> {
            let digits = cursor
                .text
                .get(cursor.at..cursor.at + 4)
                .and_then(|digits| std::str::from_utf8(digits).ok())
                .filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))
                .ok_or_else(unread)?;
            cursor.at += 4;
            u32::from_str_radix(digits, 16).map_err(|_| unread())
        };
        let first = four(self)?;
        if !(0xD800..0xDC00).contains(&first) {
            return char::from_u32(first).ok_or_else(unread);
        }
        if self.text.get(self.at..self.at + 2) != Some(b"\\u") {
            return Err(unread());
        }
        self.at += 2;
        let second = four(self)?;
        if !(0xDC00..0xE000).contains(&second) {
            return Err(unread());
        }
        char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)).ok_or_else(unread)
    }
}

impl Operation {
    fn read(query: &str, variables: &Value) -> Result<Self, String> {
        // the variables a caller sends are folded into the query's own text so an argument reads the same either way
        let expanded = fold_variables(query, variables)?;
        let mut cursor = Cursor::new(&expanded);
        cursor.skip_ignored();
        let mut kind = "query".to_string();
        if let Some(word) = cursor.rest().split_whitespace().next() {
            if matches!(word, "query" | "mutation" | "subscription") {
                kind = cursor.name()?;
                if kind == "subscription" {
                    return Err("this door does not keep a subscription open".into());
                }
                // an operation may be named, and may declare its own variables before its selection
                if cursor
                    .rest()
                    .trim_start()
                    .starts_with(|symbol: char| symbol.is_ascii_alphabetic())
                {
                    let _ = cursor.name()?;
                }
                if cursor.rest().trim_start().starts_with('(') {
                    cursor.expect(b'(', "the declared variables were expected")?;
                    let mut depth = 1;
                    while let Some(byte) = cursor.peek() {
                        cursor.at += 1;
                        match byte {
                            b'(' => depth += 1,
                            b')' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        let fields = cursor.selection()?;
        if fields.is_empty() {
            return Err("a query has to ask for something".into());
        }
        if fields.len() > MOST_FIELDS {
            return Err(format!("a query may ask for {MOST_FIELDS} fields at once"));
        }
        Ok(Self { kind, fields })
    }
}

/// Replace `$name` where it stands with the variable the caller sent, and refuse one that was not sent.
fn fold_variables(query: &str, variables: &Value) -> Result<String, String> {
    let mut written = String::with_capacity(query.len());
    let mut rest = query;
    while let Some(at) = next_variable(rest) {
        written.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let end = after
            .find(|symbol: char| !(symbol.is_ascii_alphanumeric() || symbol == '_'))
            .unwrap_or(after.len());
        let named = &after[..end];
        let behind = after[end..].trim_start();
        // `$name:` is the declaration, not a use: it stays as written
        if behind.starts_with(':') {
            written.push('$');
            written.push_str(named);
            rest = &after[end..];
            continue;
        }
        let held = variables.get(named).ok_or_else(|| {
            format!("the variable ${named} was declared but no value was sent for it")
        })?;
        written.push_str(&as_graphql(held));
        rest = &after[end..];
    }
    written.push_str(rest);
    Ok(written)
}

/// Where the next `$` stands that names a variable. One inside a string or a comment is only a sign.
fn next_variable(text: &str) -> Option<usize> {
    let (mut in_string, mut in_comment, mut escaped) = (false, false, false);
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            _ if escaped => escaped = false,
            b'\n' => in_comment = false,
            _ if in_comment => {}
            b'\\' if in_string => escaped = true,
            b'"' => in_string = !in_string,
            b'#' if !in_string => in_comment = true,
            b'$' if !in_string => return Some(at),
            _ => {}
        }
    }
    None
}

/// A variable's own value, written the way a query would have written it.
fn as_graphql(value: &Value) -> String {
    match value {
        // JSON writes a string with the same escapes this door reads
        Value::String(_) => value.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(as_graphql).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(held) => format!(
            "{{{}}}",
            held.iter()
                .map(|(key, inner)| format!("{key}: {}", as_graphql(inner)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Answering a field
// ---------------------------------------------------------------------------

/// A rate as this door answers it: text with every digit it has, or null when there is none.
fn shown_rate(rate: Option<Money>) -> Value {
    rate.map_or(Value::Null, |rate| json!(rate.to_every_place()))
}

type Shown = Result<(Value, &'static str), String>;

fn path(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_string()).collect()
}

/// Read one address.
async fn read(
    engine: &dyn Engine,
    parts: &[&str],
    query: Vec<(&'static str, String)>,
) -> Result<Value, String> {
    engine
        .call(Call {
            method: "GET",
            path: path(parts),
            query,
            body: Value::Null,
        })
        .await
}

/// Send one change to its address.
async fn send(
    engine: &dyn Engine,
    method: &'static str,
    parts: &[&str],
    body: Value,
) -> Result<Value, String> {
    engine
        .call(Call {
            method,
            path: path(parts),
            query: Vec::new(),
            body,
        })
        .await
}

fn rows(answered: Value) -> Result<Vec<Value>, String> {
    match answered {
        Value::Array(rows) => Ok(rows),
        _ => Err("the engine did not answer a list".to_string()),
    }
}

/// The arguments that were given, under the names the address knows them by.
fn passed_on(field: &Field, names: &[(&str, &'static str)]) -> Vec<(&'static str, String)> {
    names
        .iter()
        .filter(|(name, _)| !matches!(field.argued(name), None | Some(Value::Null)))
        .map(|(name, known_as)| (*known_as, field.named(name)))
        .collect()
}

async fn query_field(field: &Field, engine: &dyn Engine) -> Shown {
    match field.name.as_str() {
        "accounts" => {
            field.takes(&["account_type", "is_active", "limit"])?;
            let limit = field.limit()?;
            let wanted = field
                .argued("account_type")
                .map(|_| field.named("account_type"));
            let active = field.argued("is_active").and_then(Value::as_bool);
            let balances = balances(field, engine).await?;
            let shown = rows(read(engine, &["accounting", "accounts"], Vec::new()).await?)?
                .iter()
                .map(|row| account(row, &balances))
                .filter(|row| {
                    wanted.as_ref().is_none_or(|kind| {
                        kind == "null" || text_of(row, "account_type").eq_ignore_ascii_case(kind)
                    }) && active.is_none_or(|active| row["is_active"] == json!(active))
                })
                .take(limit)
                .collect();
            Ok((Value::Array(shown), "AccountType"))
        }
        "account" => {
            field.takes(&["id"])?;
            let row = account_by_id(&field.id()?, engine).await?;
            Ok((
                account(&row, &balances(field, engine).await?),
                "AccountType",
            ))
        }
        "journal_entries" => {
            field.takes(&["start_date", "end_date", "status", "limit"])?;
            let limit = field.limit()?;
            let status = field.argued("status").map(|_| field.named("status"));
            let asked = passed_on(
                field,
                &[("start_date", "start_date"), ("end_date", "end_date")],
            );
            let shown = rows(read(engine, &["accounting", "journal-entries"], asked).await?)?
                .iter()
                .filter(|row| {
                    status.as_ref().is_none_or(|status| {
                        status == "null" || text_of(row, "status").eq_ignore_ascii_case(status)
                    })
                })
                .take(limit)
                .map(journal_entry)
                .collect::<Result<Vec<_>, _>>()?;
            Ok((Value::Array(shown), "JournalEntry"))
        }
        "journal_entry" => {
            field.takes(&["id"])?;
            let id = field.id()?;
            let row = read(engine, &["accounting", "journal-entries", &id], Vec::new()).await?;
            Ok((journal_entry(&row)?, "JournalEntry"))
        }
        "transactions" => {
            field.takes(&["account_id", "status", "start_date", "end_date", "limit"])?;
            field.limit()?;
            let asked = passed_on(
                field,
                &[
                    ("account_id", "connection_id"),
                    ("status", "status"),
                    ("start_date", "start_date"),
                    ("end_date", "end_date"),
                    ("limit", "limit"),
                ],
            );
            let shown = rows(read(engine, &["bank-feed", "transactions"], asked).await?)?
                .iter()
                .map(transaction)
                .collect();
            Ok((Value::Array(shown), "Transaction"))
        }
        "financial_statements" => {
            field.takes(&["statement_type", "start_date", "end_date"])?;
            Ok((
                Value::Array(vec![statement(field, engine).await?]),
                "FinancialStatement",
            ))
        }
        "budgets" => {
            field.takes(&["limit"])?;
            let plans = ["records", "budget-register", "budgets"];
            let mut shown = Vec::new();
            for plan in rows(read(engine, &plans, Vec::new()).await?)?
                .iter()
                .take(field.limit()?)
            {
                shown.push(budget(plan, field, engine).await?);
            }
            Ok((Value::Array(shown), "Budget"))
        }
        "alerts" => {
            field.takes(&["status", "severity", "category", "limit"])?;
            field.limit()?;
            let asked = passed_on(
                field,
                &[
                    ("status", "status"),
                    ("severity", "severity"),
                    ("category", "category"),
                    ("limit", "limit"),
                ],
            );
            let shown = rows(read(engine, &["alerts"], asked).await?)?
                .iter()
                .map(|row| {
                    picked(
                        row,
                        &[
                            "id",
                            "title",
                            "message",
                            "severity",
                            "category",
                            "status",
                            "created_at",
                        ],
                    )
                })
                .collect();
            Ok((Value::Array(shown), "Alert"))
        }
        "notifications" => {
            field.takes(&["user_id", "unread_only", "limit"])?;
            field.limit()?;
            let user = field.named("user_id");
            if user.trim().is_empty() || user == "null" || user == "." || user == ".." {
                return Err("the field notifications needs a user_id".to_string());
            }
            let asked = passed_on(field, &[("unread_only", "unread_only"), ("limit", "limit")]);
            let inbox = read(engine, &["notifications", &user], asked).await?;
            let shown = rows(inbox["notifications"].clone())?
                .iter()
                .map(notification)
                .collect();
            Ok((Value::Array(shown), "Notification"))
        }
        "currencies" => {
            field.takes(&[])?;
            let mut shown = Vec::new();
            for row in rows(read(engine, &["currency", "currencies"], Vec::new()).await?)? {
                let mut one = picked(&row, &["code", "name", "symbol"]);
                one["exchange_rate_to_usd"] =
                    shown_rate(engine.rate("USD", text_of(&row, "code"))?);
                shown.push(one);
            }
            Ok((Value::Array(shown), "Currency"))
        }
        "exchange_rate" => {
            field.takes(&["from_currency", "to_currency"])?;
            let from = field.named("from_currency").to_uppercase();
            let to = field.named("to_currency").to_uppercase();
            Ok((shown_rate(engine.rate(&from, &to)?), "String"))
        }
        "health" => Ok((
            json!({"status": "healthy", "service": "graphql-api"}),
            "Health",
        )),
        other => Err(format!("the field {other} is not part of this schema")),
    }
}

/// The named fields of a record, null where it does not hold one.
fn picked(row: &Value, names: &[&str]) -> Value {
    Value::Object(
        names
            .iter()
            .map(|name| {
                let held = row.get(*name).cloned().unwrap_or(Value::Null);
                ((*name).to_string(), held)
            })
            .collect(),
    )
}

async fn account_by_id(id: &str, engine: &dyn Engine) -> Result<Value, String> {
    rows(read(engine, &["accounting", "accounts"], Vec::new()).await?)?
        .into_iter()
        .find(|row| text_of(row, "id") == id)
        .ok_or_else(|| format!("no account has the id {id}"))
}

/// What each account holds, by its number. The trial balance works it out, and is asked only when a balance was.
async fn balances(
    field: &Field,
    engine: &dyn Engine,
) -> Result<BTreeMap<String, (Money, Money)>, String> {
    let mut held = BTreeMap::new();
    if !field.asks_for("balance") {
        return Ok(held);
    }
    let report = read(engine, &["accounting", "trial-balance"], Vec::new()).await?;
    for row in rows(report["accounts"].clone())? {
        held.insert(
            text_of(&row, "account_number").to_string(),
            (amount(&row, "debit")?, amount(&row, "credit")?),
        );
    }
    Ok(held)
}

/// An account of the chart. Its balance counts up on its own normal side, so an overdrawn one is below zero.
fn account(row: &Value, balances: &BTreeMap<String, (Money, Money)>) -> Value {
    let mut shown = picked(
        row,
        &[
            "id",
            "name",
            "account_number",
            "account_type",
            "normal_balance",
            "created_at",
        ],
    );
    shown["balance"] =
        balances
            .get(text_of(row, "account_number"))
            .map_or(Value::Null, |(debit, credit)| {
                let balance = if text_of(row, "normal_balance") == "debit" {
                    debit.minus(credit)
                } else {
                    credit.minus(debit)
                };
                json!(balance.to_every_place())
            });
    // an account is in use unless its record says otherwise
    shown["is_active"] = json!(row
        .get("is_active")
        .and_then(Value::as_bool)
        .unwrap_or(true));
    shown
}

fn journal_entry(row: &Value) -> Result<Value, String> {
    let mut debits = Money::zero();
    let mut credits = Money::zero();
    let mut lines = Vec::new();
    for line in row["lines"].as_array().into_iter().flatten() {
        let (debit, credit) = (amount(line, "debit")?, amount(line, "credit")?);
        lines.push(json!({
            "account_number": line.get("account_number"),
            "description": line.get("description"),
            "debit": debit.to_every_place(),
            "credit": credit.to_every_place(),
        }));
        debits = debits.plus(&debit);
        credits = credits.plus(&credit);
    }
    let mut shown = picked(
        row,
        &[
            "id",
            "entry_date",
            "description",
            "source_module",
            "status",
            "created_by",
        ],
    );
    shown["lines"] = Value::Array(lines);
    shown["is_balanced"] = json!(debits == credits);
    shown["total_debit"] = json!(debits.to_every_place());
    shown["total_credit"] = json!(credits.to_every_place());
    Ok(shown)
}

/// A line of a bank feed. Nothing in a feed says who sent it or how likely it is to be a fraud, so those are null.
fn transaction(row: &Value) -> Value {
    json!({
        "id": row.get("id"),
        "account_id": row.get("bank_connection_id"),
        "transaction_id": row.get("external_id"),
        "amount": row.get("amount"),
        "transaction_type": row.get("transaction_type"),
        "sender_account_id": Value::Null,
        "recipient_account_id": Value::Null,
        "timestamp": row.get("date"),
        "status": row.get("status"),
        "fraud_score": Value::Null,
        "fraud_flag": Value::Null,
    })
}

/// One statement, worked out from the ledger when it is asked for. It is kept nowhere, so it has no id.
async fn statement(field: &Field, engine: &dyn Engine) -> Result<Value, String> {
    let kind = field
        .named("statement_type")
        .to_lowercase()
        .replace('-', "_");
    let (start, end) = (field.named("start_date"), field.named("end_date"));
    let period = || vec![("start_date", start.clone()), ("end_date", end.clone())];
    let (address, asked) = match kind.as_str() {
        "income_statement" => ("income-statement", period()),
        "cash_flow" => ("cash-flow", period()),
        "balance_sheet" => ("balance-sheet", vec![("as_of_date", end.clone())]),
        "trial_balance" => ("trial-balance", vec![("as_of_date", end.clone())]),
        _ => {
            return Err(
                "statement_type is income_statement, balance_sheet, trial_balance or cash_flow"
                    .to_string(),
            )
        }
    };
    let asked = asked
        .into_iter()
        .filter(|(_, given)| !given.is_empty())
        .collect();
    let content = read(engine, &["accounting", address], asked).await?;
    Ok(json!({
        "id": Value::Null,
        "statement_type": kind,
        "start_date": start,
        "end_date": end,
        "content": content.to_string(),
        "generated_by": "accounting",
    }))
}

/// A plan of the Book. What was spent comes from the ledger, and is asked only when it was.
async fn budget(plan: &Value, field: &Field, engine: &dyn Engine) -> Result<Value, String> {
    let lines = plan["lines"].as_array().cloned().unwrap_or_default();
    let category = lines
        .first()
        .map(|line| text_of(line, "category"))
        .filter(|first| lines.iter().all(|line| text_of(line, "category") == *first));
    let (mut spent, mut left) = (Value::Null, Value::Null);
    if field.asks_for("spent_amount") || field.asks_for("remaining_amount") {
        let id = text_of(plan, "id");
        let address = ["records", "budget-register", "budgets", id, "variance"];
        let report = read(engine, &address, Vec::new()).await?;
        spent = report["total_against_plan"].clone();
        left = report["remaining_amount"].clone();
    }
    Ok(json!({
        "id": plan.get("id"),
        "name": plan.get("name"),
        // a plan over several categories has no one category
        "category": category,
        "allocated_amount": plan.get("total_budgeted"),
        "spent_amount": spent,
        "remaining_amount": left,
        "period": format!("{} to {}", text_of(plan, "start_date"), text_of(plan, "end_date")),
    }))
}

fn notification(row: &Value) -> Value {
    let mut shown = picked(
        row,
        &["id", "type", "title", "message", "priority", "created_at"],
    );
    shown["user_id"] = json!(row.get("owner"));
    shown["is_read"] = json!(text_of(row, "status") == "read");
    shown
}

fn done(message: &str, id: &Value) -> Shown {
    Ok((
        json!({"success": true, "message": message, "id": id}),
        "MutationResult",
    ))
}

async fn mutation(field: &Field, engine: &dyn Engine) -> Shown {
    let input = field.argued("input").cloned().unwrap_or_else(|| json!({}));
    match field.name.as_str() {
        "create_account" => {
            field.takes(&["input"])?;
            for needed in ["name", "account_number"] {
                if text_of(&input, needed).trim().is_empty() {
                    return Err(format!("an account needs {needed}"));
                }
            }
            let made = send(engine, "POST", &["accounting", "accounts"], input).await?;
            done("Account created", &made["id"])
        }
        "update_account" => {
            field.takes(&["id", "input"])?;
            let held = account_by_id(&field.id()?, engine).await?;
            let address = ["accounting", "accounts", text_of(&held, "account_number")];
            send(engine, "PUT", &address, input).await?;
            done("Account updated", &held["id"])
        }
        "create_journal_entry" => {
            field.takes(&["input"])?;
            create_journal_entry(input, engine).await
        }
        "create_transaction" => Err(
            "a transaction cannot be created here: import it with the bank feed, or record it as a journal entry"
                .to_string(),
        ),
        "convert_currency" => {
            field.takes(&["input"])?;
            Ok((convert_currency(field, engine)?, "ConversionResult"))
        }
        "acknowledge_alert" | "resolve_alert" => {
            field.takes(&["id"])?;
            let id = field.id()?;
            let (step, said) = if field.name == "resolve_alert" {
                ("resolve", "Alert resolved")
            } else {
                ("acknowledge", "Alert acknowledged")
            };
            let changed = send(engine, "PUT", &["alerts", &id, step], json!({})).await?;
            done(said, &changed["id"])
        }
        "mark_notification_read" => {
            field.takes(&["id"])?;
            let id = field.id()?;
            let when = json!({"read_at": written_now()});
            send(engine, "PUT", &["notifications", &id, "read"], when).await?;
            done("Notification marked as read", &json!(id))
        }
        other => Err(format!("the mutation {other} is not part of this schema")),
    }
}

/// A journal entry must balance exactly, a draft as well, because a client was always told so here.
async fn create_journal_entry(mut entry: Value, engine: &dyn Engine) -> Shown {
    let mut debits = Money::zero();
    let mut credits = Money::zero();
    for line in entry["lines"].as_array().into_iter().flatten() {
        debits = debits.plus(&amount(line, "debit")?);
        credits = credits.plus(&amount(line, "credit")?);
    }
    if debits != credits {
        return Ok((
            json!({
                "success": false,
                "message": format!(
                    "Journal entry is not balanced. Debits: {}, Credits: {}",
                    debits.to_every_place(),
                    credits.to_every_place()
                ),
                "id": Value::Null
            }),
            "MutationResult",
        ));
    }
    // the ledger writes the name of a source with a capital
    if text_of(&entry, "source_module").eq_ignore_ascii_case("manual") {
        entry["source_module"] = json!("Manual");
    }
    let draft = or_default(&entry, "status", "draft") == "draft";
    let made = send(engine, "POST", &["accounting", "journal-entries"], entry).await?;
    let said = if draft {
        "Journal entry saved as a draft. Send the status posted to post it."
    } else {
        "Journal entry created"
    };
    done(said, &made["id"])
}

fn amount(held: &Value, key: &str) -> Result<Money, String> {
    match held.get(key) {
        None | Some(Value::Null) => Ok(Money::zero()),
        Some(value) => Money::parse(&match value {
            Value::String(written) => written.clone(),
            other => other.to_string(),
        })
        .map_err(|error| format!("{key} is not an amount: {error}")),
    }
}

fn convert_currency(field: &Field, engine: &dyn Engine) -> Result<Value, String> {
    let given = field.argued("input").cloned().unwrap_or(Value::Null);
    let from = given
        .get("from_currency")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_uppercase();
    let to = given
        .get("to_currency")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_uppercase();
    let amount = amount(&given, "amount")?;
    let rate = engine
        .rate(&from, &to)?
        .ok_or_else(|| format!("No exchange rate found for {from} to {to}"))?;
    Ok(json!({
        "from_currency": from,
        "to_currency": to,
        "original_amount": amount.to_fixed(2),
        "converted_amount": amount.times(&rate).to_fixed(2),
        "rate_used": rate.to_every_place(),
    }))
}

// ---------------------------------------------------------------------------
// Answering a selection
// ---------------------------------------------------------------------------

/// Cut the answer down to the fields that were asked for, and only those. One that does not exist is refused by name.
fn project(value: &Value, asked: &Field, type_name: &'static str) -> Result<Value, String> {
    match value {
        Value::Object(held) => {
            if asked.children.is_empty() {
                return Err(format!("say which fields of {} you want", asked.name));
            }
            let mut answered = Map::new();
            for child in &asked.children {
                if child.name == "__typename" {
                    answered.insert("__typename".to_string(), json!(type_name));
                    continue;
                }
                let inner = held
                    .get(&child.name)
                    .ok_or_else(|| format!("{} has no field {}", asked.name, child.name))?;
                answered.insert(child.name.clone(), project(inner, child, type_name)?);
            }
            Ok(Value::Object(answered))
        }
        Value::Array(items) => items
            .iter()
            .map(|item| project(item, asked, type_name))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        scalar => Ok(scalar.clone()),
    }
}

fn written_now() -> String {
    dates::written_at(clock::moment())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::task::{Context, Poll, Waker};

    /// An engine with two accounts, and a note of what it was asked to do.
    #[derive(Default)]
    struct Small(Mutex<Vec<(String, Value)>>);

    impl Engine for Small {
        fn call(&self, call: Call) -> Answered<'_> {
            let address = format!("{} /{}", call.method, call.path.join("/"));
            let answered = match address.as_str() {
                "GET /accounting/accounts" => Ok(json!([
                    {"id": "a-1", "name": "Café", "account_number": "10", "account_type": "asset", "normal_balance": "debit"},
                    {"id": "a-2", "name": "Loan", "account_number": "20", "account_type": "liability", "normal_balance": "credit"}
                ])),
                "GET /accounting/trial-balance" => Ok(json!({"accounts": [
                    {"account_number": "10", "debit": "0", "credit": "12345678901234567890.05"},
                    {"account_number": "20", "debit": "0", "credit": "7.5"}
                ]})),
                "POST /accounting/journal-entries" => Ok(json!({"id": "je-1"})),
                "POST /accounting/accounts" => Ok(json!({"id": "a-3"})),
                _ => Err(format!("nothing at {address}")),
            };
            self.0.lock().expect("the list").push((address, call.body));
            Box::pin(async move { answered })
        }

        fn rate(&self, from: &str, to: &str) -> Result<Option<Money>, String> {
            Ok(match (from, to) {
                ("USD", "EUR") => Some(Money::parse("0.95").expect("a rate")),
                (one, other) if one == other => Some(Money::from_i64(1)),
                _ => None,
            })
        }
    }

    /// The small engine answers at once, so one look is enough.
    fn answered(payload: Value, engine: &Small) -> Result<Value, StoreError> {
        let mut asked = std::pin::pin!(graphql_request(&payload, engine));
        match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(answer) => answer,
            Poll::Pending => panic!("the small engine never waits"),
        }
    }

    fn ask(query: &str) -> Value {
        answered(json!({"query": query}), &Small::default()).expect("an answer")
    }

    fn complaint(answer: &Value) -> &str {
        answer["errors"][0]["message"].as_str().unwrap_or_default()
    }

    #[test]
    fn a_query_answers_the_books_rows_with_the_fields_and_filters_it_asks_for() {
        let answer = ask("{ accounts { id name balance is_active __typename } }");
        assert_eq!(
            answer["data"]["accounts"],
            json!([
                {"id": "a-1", "name": "Café", "balance": "-12345678901234567890.05", "is_active": true, "__typename": "AccountType"},
                {"id": "a-2", "name": "Loan", "balance": "7.50", "is_active": true, "__typename": "AccountType"}
            ])
        );
        let filtered = ask(r#"{ accounts(account_type: "liability") { id } }"#);
        assert_eq!(filtered["data"]["accounts"], json!([{"id": "a-2"}]));
        assert_eq!(
            ask("{ accounts(limit: 1) { id } }")["data"]["accounts"],
            json!([{"id": "a-1"}])
        );
        assert_eq!(
            ask("{ accounts(is_active: false) { id } }")["data"]["accounts"],
            json!([])
        );
        assert!(complaint(&ask(r#"{ account(id: "a-9") { id } }"#)).contains("a-9"));
    }

    #[test]
    fn a_balance_is_worked_out_only_when_it_is_asked_for() {
        let engine = Small::default();
        answered(json!({"query": "{ accounts { id } }"}), &engine).expect("an answer");
        assert_eq!(engine.0.lock().expect("the list").len(), 1);
    }

    #[test]
    fn what_is_outside_the_schema_is_refused_by_name() {
        let answer = ask("{ ledger_balances { total } }");
        assert_eq!(answer["data"], json!({}));
        assert!(complaint(&answer).contains("ledger_balances"));
        assert!(complaint(&ask("{ accounts { colour } }")).contains("colour"));
        assert!(complaint(&ask("{ accounts(colour: 1) { id } }")).contains("colour"));
        assert!(complaint(&ask("{ accounts }")).contains("which fields"));
        // a fragment would answer under names this door does not read, so it is refused rather than guessed at
        let fragment = ask("query { accounts { ... on AccountType { id } } }");
        assert!(complaint(&fragment).contains("fragments"));
        let nonsense = answered(json!({"query": "  "}), &Small::default()).expect_err("a refusal");
        assert!(matches!(nonsense, StoreError::Invalid(_)));
    }

    #[test]
    fn a_query_that_goes_too_deep_or_asks_too_much_is_refused() {
        let deep = format!("{}id{}", "{ a ".repeat(100_000), " }".repeat(100_000));
        assert!(complaint(&ask(&deep)).contains("levels deep"));
        let list = format!(
            "{{ accounts(account_type: {}1) {{ id }} }}",
            "[".repeat(100_000)
        );
        assert!(complaint(&ask(&list)).contains("levels deep"));
        let wide = format!("{{ {} }}", "health { status } ".repeat(21));
        assert!(complaint(&ask(&wide)).contains("at once"));
    }

    #[test]
    fn a_rate_is_answered_where_one_is_known_and_nowhere_else() {
        let known = ask("{ exchange_rate(from_currency: \"usd\", to_currency: \"eur\") }");
        assert_eq!(known["data"]["exchange_rate"], json!("0.95"));
        // a pair without a rate has none, which is not the same as a rate of one
        let unknown = ask("{ exchange_rate(from_currency: \"USD\", to_currency: \"ZAR\") }");
        assert_eq!(unknown["data"]["exchange_rate"], Value::Null);
        assert!(unknown.get("errors").is_none());
    }

    #[test]
    fn a_long_amount_is_converted_to_the_last_digit() {
        let answer = ask(
            r#"mutation { convert_currency(input: {from_currency: "USD", to_currency: "USD", amount: 12345678901234567890.12})
            { original_amount } }"#,
        );
        assert_eq!(
            answer["data"]["convert_currency"]["original_amount"],
            json!("12345678901234567890.12")
        );
    }

    #[test]
    fn a_conversion_uses_the_books_rate_and_refuses_a_pair_without_one() {
        let known = ask(
            r#"mutation { convert_currency(input: {from_currency: "USD", to_currency: "EUR", amount: 100})
            { converted_amount rate_used original_amount } }"#,
        );
        let converted = &known["data"]["convert_currency"];
        assert_eq!(converted["converted_amount"], json!("95.00"));
        assert_eq!(converted["rate_used"], json!("0.95"));

        let unknown = ask(
            r#"mutation { convert_currency(input: {from_currency: "USD", to_currency: "ZAR", amount: 100})
            { converted_amount rate_used } }"#,
        );
        assert_eq!(unknown["data"], json!({}));
        assert_eq!(complaint(&unknown), "No exchange rate found for USD to ZAR");
    }

    #[test]
    fn a_change_is_made_once_or_refused_and_never_only_said() {
        let engine = Small::default();
        let entry = |debit: &str| {
            json!({"query": format!(
                "mutation {{ create_journal_entry(input: {{description: \"d\", source_module: \"manual\", lines: [
                    {{account_number: \"10\", debit: {debit}, credit: 0}}, {{account_number: \"20\", debit: 0, credit: 100}}]}})
                    {{ success message id }} }}")})
        };
        let made = answered(entry("100"), &engine).expect("an answer");
        assert_eq!(made["data"]["create_journal_entry"]["id"], json!("je-1"));
        assert!(made["data"]["create_journal_entry"]["message"]
            .as_str()
            .is_some_and(|said| said.contains("draft")));
        // the smallest difference is refused, and nothing is sent
        let off = answered(entry("100.0000000001"), &engine).expect("an answer");
        assert_eq!(off["data"]["create_journal_entry"]["success"], json!(false));
        let asked = engine.0.lock().expect("the list");
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].1["source_module"], json!("Manual"));

        let refused = ask("mutation { create_transaction(input: {amount: 1}) { success id } }");
        assert_eq!(refused["data"], json!({}));
        assert!(complaint(&refused).contains("bank feed"));
        // an address that refuses is an error here, and not a success
        let missing = ask(r#"mutation { resolve_alert(id: "x") { success } }"#);
        assert!(complaint(&missing).contains("nothing at"));
    }

    #[test]
    fn text_comes_through_as_it_was_written() {
        let named = |payload: Value| {
            let engine = Small::default();
            let answer = answered(payload, &engine).expect("an answer");
            assert!(answer.get("errors").is_none(), "{answer}");
            let asked = engine.0.lock().expect("the list");
            asked[0].1["name"].as_str().unwrap_or_default().to_string()
        };
        // a dollar sign in a text names no variable, and a letter may be more than one byte
        let written = r#"mutation { create_account(input: {name: "Café $5 \u00e9 \ud83d\ude00", account_number: "3"}) { id } }"#;
        assert_eq!(named(json!({"query": written})), "Café $5 é 😀");
        let difficult = "a \"quote\", a \\ and a\nline $name";
        let sent = "mutation ($n: String) { create_account(input: {name: $n, account_number: \"3\"}) { id } }";
        assert_eq!(
            named(json!({"query": sent, "variables": {"n": difficult}})),
            difficult
        );
    }

    #[test]
    fn a_variable_is_folded_into_the_argument_it_stands_for() {
        let answer = answered(
            json!({"query": "query Ledger($kind: String) { accounts(account_type: $kind) { id } }",
                   "variables": {"kind": "asset"}}),
            &Small::default(),
        )
        .expect("an answer");
        assert_eq!(answer["data"]["accounts"], json!([{"id": "a-1"}]));
        // a variable with no value sent is refused rather than answered as empty
        let missing = ask("query ($kind: String) { accounts(account_type: $kind) { id } }");
        assert!(complaint(&missing).contains("$kind"));
    }
}
