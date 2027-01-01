//! The three statements, read from the journal and nothing else, and the checks that they agree with it.
//!
//! A trial balance, a profit and loss and a balance sheet are three ways of adding up the same posted lines. This module adds
//! them up once, exactly, and answers whether each statement agrees with the entries and with the other two for any two
//! dates: the trial balance's columns are equal, the balance sheet balances on both days, the profit and loss between the
//! days is the revenue and expense lines of the entries between them, and it is also the change in the profit the two
//! balance sheets carry. Nothing here posts, rounds, or leaves an account out because its figure looks odd: an account whose
//! period ran against its usual side is shown with a negative figure, because leaving it out would make the profit disagree
//! with the entries.
//!
//! A line to an account the chart does not hold is counted as well and named by the check, because a statement that
//! quietly drops it would balance while the journal does not.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use vimbai_common::dates::{on_or_after, on_or_before};
use vimbai_common::Money;
use vimbai_store::amounts::wire;
use vimbai_store::read::{field, journal_amount};
use vimbai_store::StoreError;

/// The source module of the entry that closes a year. It empties the year's revenue and expense into retained earnings and is
/// dated in the next year, so it is not what that year traded.
pub const CLOSING_ENTRY_MODULE: &str = "YearEndClose";

/// The five kinds of account a statement knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

impl Kind {
    pub fn of(word: &str) -> Option<Self> {
        match word {
            "asset" => Some(Self::Asset),
            "liability" => Some(Self::Liability),
            "equity" => Some(Self::Equity),
            "revenue" => Some(Self::Revenue),
            "expense" => Some(Self::Expense),
            _ => None,
        }
    }

    /// Whether this kind usually carries a debit balance.
    pub fn debit_side(self) -> bool {
        matches!(self, Self::Asset | Self::Expense)
    }
}

/// One account of the chart, as a statement needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub number: String,
    pub name: String,
    pub kind: Option<Kind>,
    /// Whether the account's own normal balance is a debit. An account can run against its kind's side, as accumulated
    /// depreciation runs against the assets it sits among.
    pub debit_normal: bool,
}

/// One posted line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub account: String,
    pub debit: Money,
    pub credit: Money,
}

/// One posted entry: its date, whether it is trading rather than a year's close, and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posted {
    pub id: String,
    pub date: String,
    pub trading: bool,
    pub lines: Vec<Line>,
}

/// A chart and the posted journal, read once.
#[derive(Debug, Clone, Default)]
pub struct Ledger {
    pub chart: Vec<Account>,
    pub journal: Vec<Posted>,
}

fn zero() -> Money {
    Money::zero()
}

impl Ledger {
    /// Read a chart of accounts and a journal whose entries carry their `lines`, as the accounting domain keeps them. Only
    /// posted entries count; a draft or a voided entry moves nothing.
    pub fn read(chart: &[Value], entries: &[Value]) -> Result<Self, StoreError> {
        let chart = chart
            .iter()
            .map(|account| {
                let kind = Kind::of(field(account, "account_type"));
                let debit_normal = match field(account, "normal_balance") {
                    "debit" => true,
                    "credit" => false,
                    _ => kind.is_some_and(Kind::debit_side),
                };
                Account {
                    number: field(account, "account_number").to_string(),
                    name: field(account, "name").to_string(),
                    kind,
                    debit_normal,
                }
            })
            .collect();
        let mut journal = Vec::new();
        for entry in entries
            .iter()
            .filter(|entry| field(entry, "status") == "posted")
        {
            let mut lines = Vec::new();
            for line in entry
                .get("lines")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                lines.push(Line {
                    account: field(line, "account_number").to_string(),
                    debit: journal_amount(line, "debit")?,
                    credit: journal_amount(line, "credit")?,
                });
            }
            journal.push(Posted {
                id: field(entry, "id").to_string(),
                date: field(entry, "entry_date").to_string(),
                trading: field(entry, "source_module") != CLOSING_ENTRY_MODULE,
                lines,
            });
        }
        Ok(Self { chart, journal })
    }

    fn account(&self, number: &str) -> Option<&Account> {
        self.chart.iter().find(|account| account.number == number)
    }

    /// Debits and credits to each account from the posted entries dated inside the window, both ends included.
    pub fn moved(
        &self,
        from: Option<&str>,
        until: Option<&str>,
        trading_only: bool,
    ) -> BTreeMap<String, (Money, Money)> {
        let mut moved: BTreeMap<String, (Money, Money)> = BTreeMap::new();
        for entry in &self.journal {
            if trading_only && !entry.trading {
                continue;
            }
            if from.is_some_and(|first| !on_or_after(&entry.date, first)) {
                continue;
            }
            if until.is_some_and(|last| !on_or_before(&entry.date, last)) {
                continue;
            }
            for line in &entry.lines {
                let (debit, credit) = moved
                    .remove(&line.account)
                    .unwrap_or_else(|| (zero(), zero()));
                moved.insert(
                    line.account.clone(),
                    (debit.plus(&line.debit), credit.plus(&line.credit)),
                );
            }
        }
        moved
    }

    /// The accounts a window touched, in chart order, then any the chart does not hold, by number.
    fn touched<'a>(
        &'a self,
        moved: &'a BTreeMap<String, (Money, Money)>,
    ) -> Vec<(Option<&'a Account>, &'a str)> {
        let mut rows: Vec<(Option<&Account>, &str)> = self
            .chart
            .iter()
            .map(|account| (Some(account), account.number.as_str()))
            .collect();
        for number in moved.keys() {
            if self.account(number).is_none() {
                rows.push((None, number.as_str()));
            }
        }
        rows
    }

    /// Every account's balance at the end of `as_of`, in the column its sign calls for.
    pub fn trial_balance(&self, as_of: Option<&str>) -> TrialBalance {
        let moved = self.moved(None, as_of, false);
        let mut rows = Vec::new();
        let (mut debits, mut credits) = (zero(), zero());
        for (account, number) in self.touched(&moved) {
            let (debit, credit) = moved
                .get(number)
                .cloned()
                .unwrap_or_else(|| (zero(), zero()));
            let net = debit.minus(&credit);
            let (in_debit, in_credit) = if net >= zero() {
                (net, zero())
            } else {
                (zero(), zero().minus(&net))
            };
            debits = debits.plus(&in_debit);
            credits = credits.plus(&in_credit);
            rows.push(TrialRow {
                account: number.to_string(),
                name: account
                    .map(|account| account.name.clone())
                    .unwrap_or_default(),
                known: account.is_some(),
                debit: in_debit,
                credit: in_credit,
            });
        }
        TrialBalance {
            as_of: as_of.map(str::to_string),
            rows,
            total_debits: debits,
            total_credits: credits,
        }
    }

    /// What the Book earned between two days, both included: each revenue account's credits less its debits, and each
    /// expense account's debits less its credits, from trading entries only. Every account that moved is shown, with a
    /// negative figure when its period ran against its usual side.
    pub fn profit_and_loss(&self, from: &str, until: &str) -> ProfitAndLoss {
        let moved = self.moved(Some(from), Some(until), true);
        let (mut revenue, mut expense) = (Vec::new(), Vec::new());
        let (mut earned, mut spent) = (zero(), zero());
        for account in &self.chart {
            let Some((debit, credit)) = moved.get(&account.number) else {
                continue;
            };
            match account.kind {
                Some(Kind::Revenue) => {
                    let net = credit.minus(debit);
                    earned = earned.plus(&net);
                    revenue.push((account.name.clone(), net));
                }
                Some(Kind::Expense) => {
                    let net = debit.minus(credit);
                    spent = spent.plus(&net);
                    expense.push((account.name.clone(), net));
                }
                _ => {}
            }
        }
        ProfitAndLoss {
            from: from.to_string(),
            until: until.to_string(),
            revenue,
            expense,
            total_revenue: earned.clone(),
            total_expense: spent.clone(),
            net: earned.minus(&spent),
        }
    }

    /// Revenue less expense over every posted entry up to `as_of`, closings included: the profit still sitting in revenue
    /// and expense accounts, which belongs to the owners until a close moves it to retained earnings.
    pub fn profit_not_closed(&self, as_of: Option<&str>) -> Money {
        let moved = self.moved(None, as_of, false);
        let mut left = zero();
        for account in &self.chart {
            let Some((debit, credit)) = moved.get(&account.number) else {
                continue;
            };
            match account.kind {
                Some(Kind::Revenue) => left = left.plus(&credit.minus(debit)),
                Some(Kind::Expense) => left = left.minus(&debit.minus(credit)),
                _ => {}
            }
        }
        left
    }

    /// Every asset, liability and equity account at the end of `as_of`, with the profit not closed yet under equity. An
    /// account that runs against its kind's side, such as accumulated depreciation among the assets, reduces its kind.
    pub fn balance_sheet(&self, as_of: &str) -> BalanceSheet {
        let moved = self.moved(None, Some(as_of), false);
        let mut sheet = BalanceSheet {
            as_of: as_of.to_string(),
            ..BalanceSheet::default()
        };
        for account in &self.chart {
            let (debit, credit) = moved
                .get(&account.number)
                .cloned()
                .unwrap_or_else(|| (zero(), zero()));
            let (rows, total, debit_side) = match account.kind {
                Some(Kind::Asset) => (&mut sheet.assets, &mut sheet.total_assets, true),
                Some(Kind::Liability) => {
                    (&mut sheet.liabilities, &mut sheet.total_liabilities, false)
                }
                Some(Kind::Equity) => (&mut sheet.equity, &mut sheet.total_equity, false),
                _ => continue,
            };
            let carried = if debit_side {
                debit.minus(&credit)
            } else {
                credit.minus(&debit)
            };
            *total = total.plus(&carried);
            rows.push((account.name.clone(), carried));
        }
        sheet.profit_not_closed = self.profit_not_closed(Some(as_of));
        sheet.total_equity = sheet.total_equity.plus(&sheet.profit_not_closed);
        sheet
    }

    /// Whether the three statements agree with the entries, and with each other, for the days from `from` to `until`.
    /// Each disagreement is named; an empty answer means they all agree.
    pub fn check(&self, from: &str, until: &str) -> Vec<String> {
        let mut found = Vec::new();
        let day_before = vimbai_common::dates::date_after(from, -1).unwrap_or_default();

        let unknown: BTreeSet<&str> = self
            .journal
            .iter()
            .flat_map(|entry| entry.lines.iter())
            .map(|line| line.account.as_str())
            .filter(|number| self.account(number).is_none())
            .collect();
        for number in unknown {
            found.push(format!(
                "lines are posted to account {number}, which the chart does not hold"
            ));
        }
        let unplaced: Vec<&str> = self
            .chart
            .iter()
            .filter(|account| account.kind.is_none())
            .map(|account| account.number.as_str())
            .collect();
        for number in unplaced {
            found.push(format!("account {number} has no kind a statement knows"));
        }
        for entry in &self.journal {
            let (debit, credit) = entry.lines.iter().fold((zero(), zero()), |(d, c), line| {
                (d.plus(&line.debit), c.plus(&line.credit))
            });
            if debit != credit {
                found.push(format!(
                    "entry {} of {} does not balance: {} debit, {} credit",
                    entry.id,
                    entry.date,
                    (debit).to_every_place(),
                    (credit).to_every_place()
                ));
            }
        }

        for day in [day_before.as_str(), until] {
            let trial = self.trial_balance(Some(day));
            if !trial.balanced() {
                found.push(format!(
                    "the trial balance at {day} does not balance: {} debit, {} credit",
                    (trial.total_debits).to_every_place(),
                    (trial.total_credits).to_every_place()
                ));
            }
            let sheet = self.balance_sheet(day);
            if !sheet.balances() {
                found.push(format!(
                    "the balance sheet at {day} does not balance: {} of assets, {} of liabilities and equity",
                    (sheet.total_assets).to_every_place(),
                    (sheet.total_liabilities.plus(&sheet.total_equity)).to_every_place()
                ));
            }
        }

        // the profit and loss, worked out a second way straight from the lines of the entries between the two days
        let statement = self.profit_and_loss(from, until);
        let mut from_lines = zero();
        for entry in self.journal.iter().filter(|entry| entry.trading) {
            if !on_or_after(&entry.date, from) || !on_or_before(&entry.date, until) {
                continue;
            }
            for line in &entry.lines {
                match self.account(&line.account).and_then(|account| account.kind) {
                    Some(Kind::Revenue) | Some(Kind::Expense) => {
                        from_lines = from_lines.plus(&line.credit).minus(&line.debit);
                    }
                    _ => {}
                }
            }
        }
        if statement.net != from_lines {
            found.push(format!(
                "the profit from {from} to {until} is {}, but its entries add up to {}",
                (statement.net).to_every_place(),
                (from_lines).to_every_place()
            ));
        }

        // and a third way: what the two balance sheets carry as profit not closed, less what closings took out between them
        let mut closed = zero();
        for entry in self.journal.iter().filter(|entry| !entry.trading) {
            if !on_or_after(&entry.date, from) || !on_or_before(&entry.date, until) {
                continue;
            }
            for line in &entry.lines {
                if let Some(Kind::Revenue | Kind::Expense) =
                    self.account(&line.account).and_then(|account| account.kind)
                {
                    closed = closed.plus(&line.credit).minus(&line.debit);
                }
            }
        }
        let carried = self
            .profit_not_closed(Some(until))
            .minus(&self.profit_not_closed(Some(&day_before)))
            .minus(&closed);
        if statement.net != carried {
            found.push(format!(
                "the profit from {from} to {until} is {}, but the balance sheets on either side of it differ by {}",
                (statement.net).to_every_place(),
                (carried).to_every_place()
            ));
        }
        found
    }
}

/// One row of a trial balance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrialRow {
    pub account: String,
    pub name: String,
    /// Whether the chart holds the account.
    pub known: bool,
    pub debit: Money,
    pub credit: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrialBalance {
    pub as_of: Option<String>,
    pub rows: Vec<TrialRow>,
    pub total_debits: Money,
    pub total_credits: Money,
}

impl TrialBalance {
    pub fn balanced(&self) -> bool {
        self.total_debits == self.total_credits
    }

    pub fn to_json(&self) -> Value {
        json!({
            "report_date": self.as_of.clone().unwrap_or_default(),
            "accounts": self.rows.iter().map(|row| json!({
                "account_number": row.account,
                "account_name": row.name,
                "in_chart": row.known,
                "debit": wire(&row.debit),
                "credit": wire(&row.credit),
            })).collect::<Vec<_>>(),
            "total_debits": wire(&self.total_debits),
            "total_credits": wire(&self.total_credits),
            "is_balanced": self.balanced(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfitAndLoss {
    pub from: String,
    pub until: String,
    pub revenue: Vec<(String, Money)>,
    pub expense: Vec<(String, Money)>,
    pub total_revenue: Money,
    pub total_expense: Money,
    pub net: Money,
}

impl ProfitAndLoss {
    pub fn to_json(&self) -> Value {
        let rows = |rows: &[(String, Money)]| {
            rows.iter()
                .map(|(name, amount)| json!({"category": name, "amount": wire(amount)}))
                .collect::<Vec<_>>()
        };
        json!({
            "start_date": self.from,
            "end_date": self.until,
            "revenues": rows(&self.revenue),
            "expenses": rows(&self.expense),
            "total_revenue": wire(&self.total_revenue),
            "total_expense": wire(&self.total_expense),
            "net_income": wire(&self.net),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceSheet {
    pub as_of: String,
    pub assets: Vec<(String, Money)>,
    pub liabilities: Vec<(String, Money)>,
    pub equity: Vec<(String, Money)>,
    pub profit_not_closed: Money,
    pub total_assets: Money,
    pub total_liabilities: Money,
    /// Equity accounts and the profit not closed yet.
    pub total_equity: Money,
}

impl Default for BalanceSheet {
    fn default() -> Self {
        Self {
            as_of: String::new(),
            assets: Vec::new(),
            liabilities: Vec::new(),
            equity: Vec::new(),
            profit_not_closed: zero(),
            total_assets: zero(),
            total_liabilities: zero(),
            total_equity: zero(),
        }
    }
}

impl BalanceSheet {
    pub fn balances(&self) -> bool {
        self.total_assets == self.total_liabilities.plus(&self.total_equity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart() -> Vec<Value> {
        [
            ("1000", "Bank", "asset", "debit"),
            ("1500", "Accumulated depreciation", "asset", "credit"),
            ("2000", "Payables", "liability", "credit"),
            ("3000", "Capital", "equity", "credit"),
            ("3100", "Retained earnings", "equity", "credit"),
            ("4000", "Sales", "revenue", "credit"),
            ("5000", "Rent", "expense", "debit"),
        ]
        .iter()
        .map(|(number, name, kind, side)| {
            json!({"account_number": number, "name": name, "account_type": kind, "normal_balance": side})
        })
        .collect()
    }

    fn entry(id: &str, date: &str, lines: &[(&str, &str, &str)]) -> Value {
        json!({
            "id": id, "entry_date": date, "status": "posted", "source_module": "manual",
            "lines": lines.iter().map(|(account, debit, credit)| json!({"account_number": account, "debit": debit, "credit": credit})).collect::<Vec<_>>(),
        })
    }

    #[test]
    fn a_period_that_ran_against_its_side_is_shown_and_the_profit_agrees() {
        let entries = vec![
            entry(
                "a",
                "2026-01-05",
                &[("1000", "1000.00", "0"), ("3000", "0", "1000.00")],
            ),
            entry(
                "b",
                "2026-02-01",
                &[("1000", "300.00", "0"), ("4000", "0", "300.00")],
            ),
            // a refund in March bigger than March's sales
            entry(
                "c",
                "2026-03-10",
                &[("4000", "120.00", "0"), ("1000", "0", "120.00")],
            ),
            entry(
                "d",
                "2026-03-15",
                &[("5000", "50.000001", "0"), ("2000", "0", "50.000001")],
            ),
            entry(
                "e",
                "2026-03-31",
                &[("5000", "10.00", "0"), ("1500", "0", "10.00")],
            ),
        ];
        let ledger = Ledger::read(&chart(), &entries).expect("a ledger");
        let march = ledger.profit_and_loss("2026-03-01", "2026-03-31");
        assert_eq!(
            march.revenue,
            vec![("Sales".into(), Money::parse("-120").unwrap())]
        );
        assert_eq!(
            wire(&march.net),
            wire(&Money::parse("-180.000001").unwrap())
        );
        assert_eq!(
            ledger.check("2026-03-01", "2026-03-31"),
            Vec::<String>::new()
        );
        let sheet = ledger.balance_sheet("2026-03-31");
        assert!(sheet.balances(), "{sheet:?}");
        assert_eq!(
            wire(&sheet.total_assets),
            wire(&Money::parse("1170").unwrap())
        );
    }

    #[test]
    fn a_line_to_an_account_the_chart_lacks_and_an_unbalanced_entry_are_named() {
        let entries = vec![
            entry(
                "a",
                "2026-01-05",
                &[("1000", "10.00", "0"), ("9999", "0", "10.00")],
            ),
            entry(
                "b",
                "2026-01-06",
                &[("1000", "10.00", "0"), ("4000", "0", "9.99")],
            ),
        ];
        let ledger = Ledger::read(&chart(), &entries).expect("a ledger");
        let found = ledger.check("2026-01-01", "2026-01-31").join("\n");
        assert!(
            found.contains("9999, which the chart does not hold"),
            "{found}"
        );
        assert!(
            found.contains("entry b of 2026-01-06 does not balance"),
            "{found}"
        );
        assert!(
            found.contains("trial balance at 2026-01-31 does not balance"),
            "{found}"
        );
    }
}
