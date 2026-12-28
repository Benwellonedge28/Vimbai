//! The register as the app holds it: a Dart table written from the one register, and cases the app is tested against.

use std::fmt::Write;

use crate::formatting::monetary::format_amount;
use crate::formatting::numbers::{format_number, Places};
use crate::locales::{CodePlacement, LocaleRegistry};
use crate::{Figure, InternationalisationError};

fn dart_char(c: char) -> String {
    if c.is_ascii_graphic() && c != '\'' && c != '\\' && c != '$' {
        c.to_string()
    } else {
        format!("\\u{{{:04X}}}", u32::from(c))
    }
}

fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_ascii_graphic() || c == ' ' => out.push(c),
            c => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
        }
    }
    out.push('"');
    out
}

/// A Dart file with every language held: its tag, its name in itself, its fallback and how it writes numbers. The app reads it as
/// it is and never edits it, so the app and the engine write numbers by one register.
pub fn dart_table(registry: &LocaleRegistry) -> Result<String, InternationalisationError> {
    let mut out = String::new();
    let _ = writeln!(out, "// Written by the engine from its register of languages. Do not edit: after the register changes, run");
    let _ = writeln!(
        out,
        "// VIMBAI_WRITE_LOCALES=1 cargo test -p vimbai_internationalisation"
    );
    let _ = writeln!(
        out,
        "import 'package:vimbai_mobile_client/core/locale/locale_symbols.dart';"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "const String localeEdition = '{}';",
        registry.edition()
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "const List<LocaleSymbols> heldLocales = [");
    for one in registry.locales() {
        let numbers = registry.numbers(&one.id)?;
        let parent = one
            .parent
            .as_ref()
            .map_or("null".to_owned(), |parent| format!("'{parent}'"));
        let _ = writeln!(out, "  LocaleSymbols(");
        let _ = writeln!(out, "    tag: '{}',", one.id);
        let _ = writeln!(
            out,
            "    ownName: '{}',",
            one.own_name.chars().map(dart_char).collect::<String>()
        );
        let _ = writeln!(out, "    parent: {parent},");
        let _ = writeln!(out, "    decimal: '{}',", dart_char(numbers.decimal));
        let _ = writeln!(out, "    group: '{}',", dart_char(numbers.group));
        let _ = writeln!(out, "    minus: '{}',", dart_char(numbers.minus));
        let _ = writeln!(out, "    primaryGroup: {},", numbers.primary_group);
        let _ = writeln!(out, "    secondaryGroup: {},", numbers.secondary_group);
        let _ = writeln!(out, "    minimumGrouping: {},", numbers.minimum_grouping);
        let _ = writeln!(
            out,
            "    codeBefore: {},",
            numbers.code == CodePlacement::Before
        );
        let _ = writeln!(out, "  ),");
    }
    let _ = writeln!(out, "];");
    Ok(out)
}

/// Amounts written in every language held, as the engine writes them. The app's own tests read this file and must write the same.
pub fn expected_cases(registry: &LocaleRegistry) -> Result<String, InternationalisationError> {
    let amounts = [
        ("0", "USD", 2u8),
        ("1234.5", "USD", 2),
        ("-1500.25", "EUR", 2),
        ("1234567.891", "BRL", 2),
        ("12345", "JPY", 0),
        ("2.125", "KWD", 3),
        ("0.0000001", "USD", 2),
        ("123456789012345678901.550001", "MXN", 2),
    ];
    let mut rows = Vec::new();
    for one in registry.locales() {
        let symbols = registry.numbers(&one.id)?;
        for (amount, currency, places) in amounts {
            let figure = Figure::read(amount)?;
            let number = format_number(&figure, symbols, Places::Exact).text;
            let money = format_amount(&figure, currency, places, symbols)?.text;
            rows.push(format!(
                "  {{\"locale\": {}, \"amount\": {}, \"currency\": {}, \"places\": {places}, \"number\": {}, \"money\": {}}}",
                json_text(&one.id.to_string()),
                json_text(amount),
                json_text(currency),
                json_text(&number),
                json_text(&money)
            ));
        }
    }
    Ok(format!("[\n{}\n]\n", rows.join(",\n")))
}
