//! A suggested entry: the template it comes from, the rule that chose it, and the two sides it would move, in a stable order.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Suggested {
    pub template: &'static str,
    pub because: &'static str,
    pub debit: &'static str,
    pub credit: &'static str,
}

/// The rules that match words to a template, in the order they are tried.
pub const RULES: [(&str, &str, &str, &str); 4] = [
    ("sale", "sale", "Accounts Receivable", "Sales"),
    ("purchase", "purchase", "Purchases", "Accounts Payable"),
    (
        "depreciation",
        "depreciation",
        "Depreciation Expense",
        "Accumulated Depreciation",
    ),
    ("rent", "cash_payment", "Rent", "Bank"),
];

pub fn matching(words: &str) -> Vec<Suggested> {
    let mut found: Vec<Suggested> = RULES
        .iter()
        .filter(|(word, ..)| words.contains(word))
        .map(|(word, template, debit, credit)| Suggested {
            template,
            because: word,
            debit,
            credit,
        })
        .collect();
    found.sort();
    found
}
