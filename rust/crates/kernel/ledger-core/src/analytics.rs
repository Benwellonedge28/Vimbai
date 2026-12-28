//! Reading reports over ledger figures the caller already has: what is owed and what is due, the trial balance, a batch of
//! journal entries, and the usual ratios.
//!
//! Nothing here is stored, posted or proved. A report that says the figures agree is not evidence that an entry balances;
//! [`crate::double_entry`] decides that.
//!
//! * An amount, a percentage or a ratio leaves as text with two places, worked out exactly.
//! * A figure that needs something nobody sent is null, and what was needed is named in `missing_figures`.
//! * An amount that cannot be read is an error that names it. It is never taken as nothing.
//!
//! Until 2026-12-27 several answers were made up: receivables always took 45 days to collect, every debt was 30 days
//! overdue, provisions had fixed rates, debits and credits of journal entries were the same sum, the gross margin was the net
//! margin, and interest was taken to be 5% of what was owed. The ageing of payables counted one invoice in several bands.

use serde_json::{json, Map, Value};
use vimbai_common::dates::days_between;
use vimbai_common::figures::{hundredths, percent, percent_of_count, ratio, text, text_or_null};
use vimbai_common::money::amount_of;
use vimbai_common::Money;

/// How many rows a list of things to act on holds.
const LISTED: usize = 10;

/// The bands of an ageing, and the most days overdue each holds.
const BANDS: [(&str, i64); 4] = [
    ("Not yet due", 0),
    ("1-30 days", 30),
    ("31-60 days", 60),
    ("61-90 days", 90),
];
const OLDEST: &str = "Over 90 days";
const UNDATED: &str = "Date not known";

/// A share of the total above which a report speaks up, in hundredths.
const OLD_PAYABLES: i64 = 10;
const OLD_RECEIVABLES: i64 = 15;
const HIGH_PROVISION: i64 = 10;
const REJECTED_ENTRIES: usize = 5;
/// How far collection may run past its target, in hundredths of the target.
const SLOW_COLLECTION: i64 = 120;
/// How many entries may wait to be posted.
const WAITING_ENTRIES: usize = 20;
/// Collection slower than this many days is worth a remark.
const LONG_COLLECTION: i64 = 60;

fn word<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn rows<'a>(request: &'a Value, key: &str) -> Result<&'a [Value], String> {
    match request.get(key) {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(rows)) => Ok(rows),
        Some(_) => Err(format!("{key} must be a list")),
    }
}

/// An amount if it was sent.
fn sent(row: &Value, key: &str) -> Result<Option<Money>, String> {
    match row.get(key) {
        None | Some(Value::Null) => Ok(None),
        given => amount_of(given)
            .map(Some)
            .map_err(|why| format!("{key}: {why}")),
    }
}

/// The amount of one row, which has to be there; `id` says which row is at fault.
fn needed(row: &Value, key: &str, id: &str) -> Result<Money, String> {
    match sent(row, key) {
        Ok(Some(amount)) => Ok(amount),
        Ok(None) => Err(format!("{}: {key} is missing", word(row, id))),
        Err(why) => Err(format!("{}: {why}", word(row, id))),
    }
}

/// The same for a figure of the whole question, noted when it is not there.
fn figure(request: &Value, key: &str, missing: &mut Vec<String>) -> Result<Option<Money>, String> {
    let amount = sent(request, key)?;
    if amount.is_none() {
        missing.push(key.to_owned());
    }
    Ok(amount)
}

fn total<'a>(amounts: impl Iterator<Item = &'a Money>) -> Money {
    amounts.fold(Money::zero(), |sum, amount| sum.plus(amount))
}

fn part_above(part: &Money, whole: &Money, limit: i64) -> bool {
    *part > whole.times(&hundredths(limit))
}

/// One bill or debt: its row, what is still open on it, and how many days it is overdue when its date can be read.
struct Open<'a> {
    row: &'a Value,
    amount: Money,
    overdue: Option<i64>,
}

impl Open<'_> {
    fn band(&self) -> &'static str {
        self.overdue.map_or(UNDATED, |days| {
            BANDS
                .iter()
                .find(|(_, most)| days <= *most)
                .map_or(OLDEST, |(name, _)| name)
        })
    }
}

/// The open amounts by age. Each counts in one band, so the bands add up to the total.
fn ageing(open: &[Open], all: &Money) -> Vec<(&'static str, Money, Value)> {
    let mut names: Vec<&'static str> = BANDS.iter().map(|(name, _)| *name).collect();
    names.push(OLDEST);
    if open.iter().any(|item| item.overdue.is_none()) {
        names.push(UNDATED);
    }
    names
        .into_iter()
        .map(|name| {
            let held = total(
                open.iter()
                    .filter(|item| item.band() == name)
                    .map(|item| &item.amount),
            );
            let line = json!({
                "bucket": name,
                "amount": text(&held, 2),
                "percentage": text_or_null(percent(&held, all).as_ref(), 2),
            });
            (name, held, line)
        })
        .collect()
}

fn undated(open: &[Open]) -> Vec<String> {
    open.iter()
        .filter(|item| item.overdue.is_none())
        .map(|item| format!("{}: due_date", word(item.row, "invoice_id")))
        .collect()
}

fn banded(bands: &[(&'static str, Money, Value)], name: &str) -> Money {
    total(
        bands
            .iter()
            .filter(|(band, _, _)| *band == name)
            .map(|(_, held, _)| held),
    )
}

/// What is owed to suppliers. `today` is the day the ages are counted to (`YYYY-MM-DD`).
pub fn analyze_accounts_payable(request: &Value, today: &str) -> Result<Value, String> {
    let invoices = rows(request, "invoices")?;
    let mut open = Vec::new();
    for row in invoices {
        // the supplier is paid the amount and the tax on it
        let tax = sent(row, "tax_amount")?.unwrap_or_else(Money::zero);
        open.push(Open {
            row,
            amount: needed(row, "amount", "invoice_id")?.plus(&tax),
            overdue: days_between(today, word(row, "due_date")),
        });
    }
    let owed = total(open.iter().map(|item| &item.amount));
    let mut missing = undated(&open);
    let bands = ageing(&open, &owed);

    let cash = figure(request, "available_cash", &mut missing)?;
    // the oldest bill first; a bill whose date cannot be read comes last
    open.sort_by_key(|item| (item.overdue.is_none(), std::cmp::Reverse(item.overdue)));
    let mut left = cash.clone();
    let mut schedule = Vec::new();
    for item in &open {
        let (status, priority) = match &left {
            None => ("Cash Not Known", "Normal"),
            Some(cash) if *cash >= item.amount => ("Scheduled for Payment", "Normal"),
            Some(_) => ("Pending Cash", "High"),
        };
        if status == "Scheduled for Payment" {
            left = left.map(|cash| cash.minus(&item.amount));
        }
        schedule.push(json!({
            "invoice_id": word(item.row, "invoice_id"),
            "vendor_name": word(item.row, "vendor_name"),
            "amount": text(&item.amount, 2),
            "due_date": word(item.row, "due_date"),
            "status": status,
            "priority": priority,
        }));
    }

    let shortfall = cash.as_ref().map(|cash| owed.minus(cash).max_zero());
    let limit = figure(request, "credit_limit", &mut missing)?;
    let used = limit.as_ref().and_then(|limit| percent(&owed, limit));
    let overdue = open
        .iter()
        .filter(|item| item.overdue.is_some_and(|days| days > 0))
        .count();

    let mut advice = Vec::new();
    if overdue > 0 {
        advice.push(format!(
            "{overdue} overdue invoices require immediate attention"
        ));
    }
    if shortfall.as_ref().is_some_and(|short| !short.is_zero()) {
        advice.push("Consider using credit facility to cover cash shortfall".to_owned());
    }
    if part_above(&banded(&bands, OLDEST), &owed, OLD_PAYABLES) {
        advice.push("Many old bills - review the payment process".to_owned());
    }

    Ok(json!({
        "company_id": word(request, "company_id"),
        "invoice_summary": {
            "total_invoices": open.len(),
            "total_outstanding": text(&owed, 2),
            "current_invoices": open.len() - overdue - undated(&open).len(),
            "overdue_invoices": overdue,
        },
        "aging_analysis": bands.into_iter().map(|(_, _, line)| line).collect::<Vec<_>>(),
        "payment_schedule": schedule,
        "cash_requirements": {
            "total_payables": text(&owed, 2),
            "available_cash": text_or_null(cash.as_ref(), 2),
            "cash_shortfall": text_or_null(shortfall.as_ref(), 2),
            "credit_utilization": text_or_null(used.as_ref(), 2),
        },
        "recommendations": advice,
        "missing_figures": missing,
    }))
}

/// What customers owe. The days to collect come from `credit_sales` over `period_days`, and the provision from
/// `provision_rates`: hundredths to set aside, by the name of the band.
pub fn analyze_accounts_receivable(request: &Value, today: &str) -> Result<Value, String> {
    let mut open = Vec::new();
    for row in rows(request, "invoices")? {
        let paid = sent(row, "amount_paid")?.unwrap_or_else(Money::zero);
        open.push(Open {
            row,
            amount: needed(row, "amount", "invoice_id")?.minus(&paid),
            overdue: days_between(today, word(row, "due_date")),
        });
    }
    let owed = total(open.iter().map(|item| &item.amount));
    let mut missing = undated(&open);
    let bands = ageing(&open, &owed);

    let sales = figure(request, "credit_sales", &mut missing)?;
    let days = figure(request, "period_days", &mut missing)?;
    let target = figure(request, "target_dso", &mut missing)?;
    let actual = sales
        .zip(days)
        .and_then(|(sales, days)| ratio(&owed.times(&days), &sales));
    let over = actual
        .as_ref()
        .zip(target.as_ref())
        .map(|(actual, target)| actual.minus(target));
    let efficiency = over
        .as_ref()
        .zip(target.as_ref())
        .and_then(|(over, target)| percent(&over.negate(), target));

    let none = json!({});
    let rates = request.get("provision_rates").unwrap_or(&none);
    let mut provision = Some(Money::zero());
    for (name, held, _) in &bands {
        // what is not due yet needs no rate, though it may have one
        if held.is_zero() || (*name == BANDS[0].0 && rates.get(name).is_none()) {
            continue;
        }
        let set_aside = figure(rates, name, &mut missing)
            .map_err(|why| format!("provision_rates: {why}"))?
            .map(|rate| held.times(&rate).over(&Money::from_i64(100)));
        provision = provision.zip(set_aside).map(|(sum, more)| sum.plus(&more));
    }

    let mut late: Vec<&Open> = open
        .iter()
        .filter(|item| item.amount > Money::zero() && item.overdue.is_some_and(|days| days > 30))
        .collect();
    late.sort_by_key(|item| std::cmp::Reverse(item.overdue));
    let plan: Vec<Value> = late
        .iter()
        .take(LISTED)
        .map(|item| {
            json!({
                "customer_id": word(item.row, "customer_id"),
                "customer_name": word(item.row, "customer_name"),
                "outstanding_amount": text(&item.amount, 2),
                "days_overdue": item.overdue,
                "priority": "High",
                "recommended_action": "Escalate to legal",
            })
        })
        .collect();

    let mut advice = Vec::new();
    if actual
        .as_ref()
        .zip(target.as_ref())
        .is_some_and(|(actual, target)| part_above(actual, target, SLOW_COLLECTION))
    {
        advice.push("DSO significantly above target - improve collection efforts");
    }
    if part_above(&banded(&bands, OLDEST), &owed, OLD_RECEIVABLES) {
        advice.push("High 90+ day receivables - escalate collection");
    }
    if provision
        .as_ref()
        .is_some_and(|sum| part_above(sum, &owed, HIGH_PROVISION))
    {
        advice.push("High bad debt risk - increase provisions");
    }

    let share = provision.as_ref().and_then(|sum| percent(sum, &owed));
    Ok(json!({
        "company_id": word(request, "company_id"),
        "ar_summary": {"total_ar": text(&owed, 2), "invoice_count": open.len()},
        "aging_schedule": bands.into_iter().map(|(_, _, line)| line).collect::<Vec<_>>(),
        "dso_analysis": {
            "actual_dso": text_or_null(actual.as_ref(), 2),
            "target_dso": text_or_null(target.as_ref(), 2),
            "dso_variance": text_or_null(over.as_ref(), 2),
            "collection_efficiency": text_or_null(efficiency.as_ref(), 2),
        },
        "collection_plan": plan,
        "bad_debt_provision": {
            "provision_amount": text_or_null(provision.as_ref(), 2),
            "provision_percentage": text_or_null(share.as_ref(), 2),
        },
        "recommendations": advice,
        "missing_figures": missing,
    }))
}

/// The trial balance and the totals of each type of account.
pub fn analyze_general_ledger(request: &Value) -> Result<Value, String> {
    let accounts = rows(request, "accounts")?;
    let (mut debits, mut credits) = (Money::zero(), Money::zero());
    let mut by_type: Map<String, Value> = Map::new();
    let mut totals = [
        ("Asset", true),
        ("Liability", false),
        ("Equity", false),
        ("Revenue", false),
        ("Expense", true),
    ]
    .map(|(name, debit)| (name, debit, Money::zero()));
    let mut lines = Vec::new();
    for row in accounts {
        let balance = needed(row, "balance", "account_id")?;
        let on_debit = match word(row, "debit_credit") {
            "Debit" => true,
            "Credit" => false,
            _ => {
                return Err(format!(
                    "{}: debit_credit must be Debit or Credit",
                    word(row, "account_id")
                ))
            }
        };
        let side = if on_debit { &mut debits } else { &mut credits };
        *side = side.plus(&balance);
        let kind = word(row, "account_type");
        for (name, debit, sum) in &mut totals {
            if *name == kind {
                // an account that stands on the other side, such as depreciation, takes away from its type
                *sum = if *debit == on_debit {
                    sum.plus(&balance)
                } else {
                    sum.minus(&balance)
                };
            }
        }
        lines.push(json!({
            "account_id": word(row, "account_id"),
            "name": word(row, "account_name"),
            "type": kind,
            "balance": text(&balance, 2),
        }));
    }
    for (name, _, sum) in &totals {
        by_type.insert((*name).to_owned(), text(sum, 2));
    }

    let variance = debits.minus(&credits).abs();
    let mut advice = Vec::new();
    if !variance.is_zero() {
        advice.push("Trial balance is not balanced - review entries");
    }
    if totals[3].2 < totals[4].2 {
        advice.push("Net loss detected - review expense controls");
    }

    Ok(json!({
        "company_id": word(request, "company_id"),
        "trial_balance": {
            "total_debits": text(&debits, 2),
            "total_credits": text(&credits, 2),
            "balanced": variance.is_zero(),
            // every digit, so that a difference below a cent is not shown as none
            "variance": variance.to_every_place(),
        },
        "account_analysis": lines,
        "balance_sheet_totals": {
            "total_assets": by_type["Asset"],
            "total_liabilities": by_type["Liability"],
            "total_equity": by_type["Equity"],
        },
        "income_statement_totals": {
            "total_revenue": by_type["Revenue"],
            "total_expenses": by_type["Expense"],
        },
        "recommendations": advice,
    }))
}

/// A batch of journal entries. An entry counts as a debit when it names the account to debit, and as a credit when it names
/// the one to credit, so an entry with one side shows as a difference.
pub fn analyze_journal_entries(request: &Value) -> Result<Value, String> {
    let entries = rows(request, "entries")?;
    let (mut debits, mut credits) = (Money::zero(), Money::zero());
    let mut one_sided = Vec::new();
    let mut waiting = Vec::new();
    for row in entries {
        let amount = needed(row, "amount", "entry_id")?;
        let named = |key: &str| !word(row, key).trim().is_empty();
        let sides = (named("debit_account"), named("credit_account"));
        if sides.0 {
            debits = debits.plus(&amount);
        }
        if sides.1 {
            credits = credits.plus(&amount);
        }
        if sides != (true, true) {
            one_sided.push(word(row, "entry_id"));
        }
        if word(row, "status") == "Pending" {
            waiting.push(json!({
                "entry_id": word(row, "entry_id"),
                "description": word(row, "description"),
                "amount": text(&amount, 2),
                "date": word(row, "entry_date"),
            }));
        }
    }
    let status = |wanted: &str| {
        entries
            .iter()
            .filter(|row| word(row, "status") == wanted)
            .count()
    };
    let described = |wanted: &str| {
        entries
            .iter()
            .filter(|row| word(row, "description").contains(wanted))
            .count()
    };
    let (posted, rejected, pending) = (status("Posted"), status("Rejected"), waiting.len());
    let variance = debits.minus(&credits).abs();

    let mut advice = Vec::new();
    if pending > WAITING_ENTRIES {
        advice.push(format!("{pending} pending entries - expedite posting"));
    }
    if rejected * 100 > entries.len() * REJECTED_ENTRIES {
        advice.push("High rejection rate - review entry procedures".to_owned());
    }
    if !one_sided.is_empty() {
        advice.push(format!(
            "{} entries name only one side or none - complete them",
            one_sided.len()
        ));
    }
    waiting.truncate(LISTED);

    Ok(json!({
        "company_id": word(request, "company_id"),
        "entries_summary": {
            "total_entries": entries.len(),
            "posted": posted,
            "pending": pending,
            "rejected": rejected,
            "posting_rate": percent_of_count(posted, entries.len()),
        },
        "entries_by_type": {
            "standard_entries": described("Standard"),
            "adjusting_entries": described("Adjusting"),
            "closing_entries": described("Closing"),
            "reversing_entries": described("Reversing"),
        },
        "pending_entries": waiting,
        "validation_results": {
            "debits_equals_credits": variance.is_zero() && one_sided.is_empty(),
            "total_debits": text(&debits, 2),
            "total_credits": text(&credits, 2),
            "variance": variance.to_every_place(),
            "one_sided_entries": one_sided,
        },
        "recommendations": advice,
    }))
}

/// The usual ratios, and how they stand against the averages of the industry, which are sent as parts of one.
pub fn analyze_financials(request: &Value) -> Result<Value, String> {
    let none = json!({});
    let sheet = request.get("financials").unwrap_or(&none);
    let mut missing = Vec::new();
    let mut need = |key: &str| figure(sheet, key, &mut missing);
    let revenue = need("revenue")?;
    let cogs = need("cogs")?;
    let net_income = need("net_income")?;
    let total_assets = need("total_assets")?;
    let total_equity = need("total_equity")?;
    let total_liabilities = need("total_liabilities")?;
    let current_assets = need("current_assets")?;
    let current_liabilities = need("current_liabilities")?;
    let inventory = need("inventory")?;
    let receivables = need("accounts_receivable")?;
    let cash = need("cash")?;
    let operating_cash = need("operating_cash_flow")?;
    let before_interest = need("profit_before_interest")?;
    let interest = need("interest_expense")?;

    let of = |part: &Option<Money>, whole: &Option<Money>| {
        part.as_ref()
            .zip(whole.as_ref())
            .and_then(|(part, whole)| percent(part, whole))
    };
    let times = |part: &Option<Money>, whole: &Option<Money>| {
        part.as_ref()
            .zip(whole.as_ref())
            .and_then(|(part, whole)| ratio(part, whole))
    };
    let less = |from: &Option<Money>, take: &Option<Money>| {
        from.as_ref()
            .zip(take.as_ref())
            .map(|(from, take)| from.minus(take))
    };
    let shown = |figure: &Option<Money>| text_or_null(figure.as_ref(), 2);

    let net_margin = of(&net_income, &revenue);
    let roe = of(&net_income, &total_equity);
    let current_ratio = times(&current_assets, &current_liabilities);
    let debt_to_equity = times(&total_liabilities, &total_equity);
    let year = receivables
        .as_ref()
        .map(|amount| amount.times(&Money::from_i64(365)));
    let dso = times(&year, &revenue);

    let averages = request.get("benchmark").unwrap_or(&none);
    let mut average = |key: &str, scale: i64| {
        figure(averages, key, &mut missing)
            .map(|figure| figure.map(|part| part.times(&Money::from_i64(scale))))
    };
    let compared = [
        ("roe", &roe, average("industry_avg_roe", 100)?, true),
        (
            "current_ratio",
            &current_ratio,
            average("industry_avg_current_ratio", 1)?,
            true,
        ),
        // the less that is owed, the better
        (
            "debt_to_equity",
            &debt_to_equity,
            average("industry_avg_debt_to_equity", 1)?,
            false,
        ),
        (
            "net_margin",
            &net_margin,
            average("industry_avg_net_margin", 100)?,
            true,
        ),
    ];
    let mut comparison = Map::new();
    let (mut better, mut judged) = (0, 0);
    for (name, company, industry, more_is_better) in &compared {
        let ahead = company
            .as_ref()
            .zip(industry.as_ref())
            .map(|(company, industry)| {
                if *more_is_better {
                    company > industry
                } else {
                    company < industry
                }
            });
        judged += usize::from(ahead.is_some());
        better += usize::from(ahead == Some(true));
        comparison.insert(
            (*name).to_owned(),
            json!({
                "company": shown(company),
                "industry": shown(industry),
                "better_than_industry": ahead,
            }),
        );
    }

    let one = Money::from_i64(1);
    let mut insights = Vec::new();
    if roe
        .as_ref()
        .zip(compared[0].2.as_ref())
        .is_some_and(|(roe, industry)| roe < industry)
    {
        insights.push(
            "ROE below industry average - consider equity efficiency improvements".to_owned(),
        );
    }
    if current_ratio.as_ref().is_some_and(|ratio| *ratio < one) {
        insights.push("Current ratio below 1.0 - potential short-term liquidity risk".to_owned());
    }
    if debt_to_equity.as_ref().is_some_and(|ratio| *ratio > one) {
        insights.push("High leverage - debt-to-equity ratio above 1.0".to_owned());
    }
    if let Some(days) = dso
        .as_ref()
        .filter(|days| **days > Money::from_i64(LONG_COLLECTION))
    {
        insights.push(format!(
            "DSO of {} days suggests collection process needs improvement",
            days.to_fixed(1)
        ));
    }
    if insights.is_empty() && missing.is_empty() {
        insights.push("All key metrics within healthy ranges".to_owned());
    }

    Ok(json!({
        "company_id": word(request, "company_id"),
        "period": word(request, "period"),
        "profitability": {
            "gross_margin": shown(&of(&less(&revenue, &cogs), &revenue)),
            "net_margin": shown(&net_margin),
            "roe": shown(&roe),
            "roa": shown(&of(&net_income, &total_assets)),
        },
        "liquidity": {
            "current_ratio": shown(&current_ratio),
            "quick_ratio": shown(&times(&less(&current_assets, &inventory), &current_liabilities)),
            "cash_ratio": shown(&times(&cash, &current_liabilities)),
            "operating_cash_flow_ratio": shown(&times(&operating_cash, &current_liabilities)),
        },
        "solvency": {
            "debt_to_equity": shown(&debt_to_equity),
            "debt_to_assets": shown(&of(&total_liabilities, &total_assets)),
            "interest_coverage": shown(&times(&before_interest, &interest)),
        },
        "efficiency": {
            "asset_turnover": shown(&times(&revenue, &total_assets)),
            "inventory_turnover": shown(&times(&cogs, &inventory)),
            "receivables_turnover": shown(&times(&revenue, &receivables)),
            "dso": shown(&dso),
        },
        "benchmark_comparison": comparison,
        "overall_score": percent_of_count(better, judged),
        "insights": insights,
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = "2026-11-03";

    /// Due 10, 45, 75 and 150 days before the day the ages are counted to.
    fn payables() -> Value {
        let bill = |id: &str, due: &str, amount: &str, tax: &str| json!({"invoice_id": id, "vendor_name": id, "due_date": due, "amount": amount, "tax_amount": tax});
        json!({
            "company_id": "C1", "available_cash": "250", "credit_limit": "2000",
            "invoices": [
                bill("I1", "2026-10-24", "100", "15"),
                bill("I2", "2026-09-19", "200", "0"),
                bill("I3", "2026-08-20", "50", "5"),
                bill("I4", "2026-06-06", "80", "0"),
            ]
        })
    }

    fn amounts(answer: &Value) -> Vec<&str> {
        answer
            .as_array()
            .expect("bands")
            .iter()
            .map(|band| band["amount"].as_str().expect("an amount"))
            .collect()
    }

    #[test]
    fn each_bill_is_in_one_band_with_its_tax_and_the_bands_add_up() {
        let out = analyze_accounts_payable(&payables(), TODAY).expect("a report");
        assert_eq!(
            amounts(&out["aging_analysis"]),
            ["0.00", "115.00", "200.00", "55.00", "80.00"]
        );
        assert_eq!(out["invoice_summary"]["total_outstanding"], "450.00");
        assert_eq!(out["invoice_summary"]["overdue_invoices"], 4);
        assert_eq!(out["cash_requirements"]["cash_shortfall"], "200.00");
        assert_eq!(out["cash_requirements"]["credit_utilization"], "22.50");
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn bills_are_paid_oldest_first_with_their_tax_while_the_cash_lasts() {
        let out = analyze_accounts_payable(&payables(), TODAY).expect("a report");
        let paid: Vec<(&str, &str, &str)> = out["payment_schedule"]
            .as_array()
            .expect("a schedule")
            .iter()
            .map(|row| {
                (
                    word(row, "invoice_id"),
                    word(row, "amount"),
                    word(row, "status"),
                )
            })
            .collect();
        // 250 pays 80 and 55, not the next 200, and then the 115 fits exactly
        assert_eq!(
            paid,
            [
                ("I4", "80.00", "Scheduled for Payment"),
                ("I3", "55.00", "Scheduled for Payment"),
                ("I2", "200.00", "Pending Cash"),
                ("I1", "115.00", "Scheduled for Payment"),
            ]
        );
    }

    #[test]
    fn a_bill_without_a_date_is_named_and_one_without_an_amount_is_refused() {
        let mut asked = payables();
        asked["invoices"][0]["due_date"] = json!("not-a-date");
        asked["available_cash"] = Value::Null;
        let out = analyze_accounts_payable(&asked, TODAY).expect("a report");
        assert_eq!(
            amounts(&out["aging_analysis"]),
            ["0.00", "0.00", "200.00", "55.00", "80.00", "115.00"]
        );
        assert_eq!(
            out["missing_figures"],
            json!(["I1: due_date", "available_cash"])
        );
        assert_eq!(out["cash_requirements"]["cash_shortfall"], Value::Null);

        asked["invoices"][1]["amount"] = json!("some");
        let refused = analyze_accounts_payable(&asked, TODAY).expect_err("refused");
        assert!(refused.starts_with("I2: amount"), "{refused}");
    }

    fn receivables() -> Value {
        let debt = |id: &str, due: &str, amount: &str, paid: &str| {
            json!({"invoice_id": id, "customer_id": id, "customer_name": id, "due_date": due,
                   "amount": amount, "amount_paid": paid})
        };
        json!({
            "company_id": "C1", "target_dso": "30", "credit_sales": "3650", "period_days": "365",
            "provision_rates": {"1-30 days": "5", "31-60 days": "10", "61-90 days": "25", "Over 90 days": "75"},
            "invoices": [
                debt("R1", "2026-11-23", "300", "100"),
                debt("R2", "2026-10-24", "200", "0"),
                debt("R3", "2026-08-25", "150", "50"),
                debt("R4", "2026-07-06", "100", "0"),
            ]
        })
    }

    #[test]
    fn the_days_to_collect_and_the_provision_come_from_what_was_sent() {
        let out = analyze_accounts_receivable(&receivables(), TODAY).expect("a report");
        assert_eq!(out["ar_summary"]["total_ar"], "600.00");
        assert_eq!(
            amounts(&out["aging_schedule"]),
            ["200.00", "200.00", "0.00", "100.00", "100.00"]
        );
        // 600 owed of 3650 sold in 365 days
        assert_eq!(
            out["dso_analysis"],
            json!({"actual_dso": "60.00", "target_dso": "30.00", "dso_variance": "30.00",
                   "collection_efficiency": "-100.00"})
        );
        // 200 at 5%, 100 at 25% and 100 at 75%
        assert_eq!(
            out["bad_debt_provision"],
            json!({"provision_amount": "110.00", "provision_percentage": "18.33"})
        );
        let plan = out["collection_plan"].as_array().expect("a plan");
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0]["customer_id"], "R4");
        assert_eq!(plan[0]["days_overdue"], 120);
        assert_eq!(plan[1]["days_overdue"], 70);
    }

    #[test]
    fn days_and_provisions_nobody_gave_the_figures_for_are_not_made_up() {
        let mut asked = receivables();
        asked["credit_sales"] = Value::Null;
        asked["provision_rates"] = json!({"1-30 days": "5", "Over 90 days": "75"});
        let out = analyze_accounts_receivable(&asked, TODAY).expect("a report");
        assert_eq!(out["dso_analysis"]["actual_dso"], Value::Null);
        assert_eq!(out["bad_debt_provision"]["provision_amount"], Value::Null);
        assert_eq!(
            out["missing_figures"],
            json!(["credit_sales", "61-90 days"])
        );
    }

    fn ledger() -> Value {
        let account = |id: &str, kind: &str, balance: &str, side: &str| {
            json!({"account_id": id, "account_name": id, "account_type": kind, "balance": balance,
                   "debit_credit": side})
        };
        json!({
            "company_id": "C1",
            "accounts": [
                account("Cash", "Asset", "500", "Debit"),
                account("Van", "Asset", "200.5", "Debit"),
                account("Van worn", "Asset", "50.5", "Credit"),
                account("Loan", "Liability", "300", "Credit"),
                account("Capital", "Equity", "360", "Credit"),
                account("Sales", "Revenue", "250", "Credit"),
                account("Rent", "Expense", "260", "Debit"),
            ]
        })
    }

    #[test]
    fn a_trial_balance_agrees_to_the_last_digit_or_not_at_all() {
        let out = analyze_general_ledger(&ledger()).expect("a report");
        assert_eq!(
            out["trial_balance"],
            json!({"total_debits": "960.50", "total_credits": "960.50", "balanced": true, "variance": "0.00"})
        );
        // what stands on the other side is taken off
        assert_eq!(out["balance_sheet_totals"]["total_assets"], "650.00");
        assert_eq!(
            out["recommendations"],
            json!(["Net loss detected - review expense controls"])
        );

        let mut off = ledger();
        off["accounts"][0]["balance"] = json!("500.004");
        let out = analyze_general_ledger(&off).expect("a report");
        assert_eq!(out["trial_balance"]["balanced"], false);
        assert_eq!(out["trial_balance"]["variance"], "0.004");
        off["accounts"][0]["debit_credit"] = json!("Left");
        assert!(analyze_general_ledger(&off).is_err());
    }

    fn entry(id: &str, about: &str, amount: &str, status: &str) -> Value {
        json!({"entry_id": id, "description": about, "amount": amount, "entry_date": "2026-10-05",
               "status": status, "debit_account": "Cash", "credit_account": "Sales"})
    }

    #[test]
    fn a_batch_of_entries_is_counted_by_its_two_sides() {
        let mut asked = json!({"company_id": "C1", "entries": [
            entry("J1", "Standard sale", "100", "Posted"),
            entry("J2", "Adjusting accrual", "50", "Pending"),
            entry("J3", "Closing entry", "30", "Rejected"),
            entry("J4", "Reversing entry", "20", "Posted"),
        ]});
        let out = analyze_journal_entries(&asked).expect("a report");
        assert_eq!(out["entries_summary"]["posting_rate"], "50.00");
        assert_eq!(out["pending_entries"][0]["amount"], "50.00");
        assert_eq!(out["validation_results"]["debits_equals_credits"], true);

        // an entry that names no account to credit
        asked["entries"][0]["credit_account"] = json!("");
        let out = analyze_journal_entries(&asked).expect("a report");
        assert_eq!(
            out["validation_results"],
            json!({"debits_equals_credits": false, "total_debits": "200.00", "total_credits": "100.00",
                   "variance": "100.00", "one_sided_entries": ["J1"]})
        );
    }

    fn financials() -> Value {
        json!({
            "company_id": "C1", "period": "2026-10",
            "financials": {"revenue": "1000", "cogs": "600", "net_income": "120", "total_assets": "2000",
                           "total_equity": "800", "total_liabilities": "1200", "current_assets": "600",
                           "current_liabilities": "400", "inventory": "150", "accounts_receivable": "200",
                           "cash": "100", "operating_cash_flow": "250", "profit_before_interest": "180",
                           "interest_expense": "60"},
            "benchmark": {"industry_avg_roe": "0.12", "industry_avg_current_ratio": "1.5",
                          "industry_avg_debt_to_equity": "1.0", "industry_avg_net_margin": "0.1"}
        })
    }

    #[test]
    fn the_ratios_are_the_textbook_ones() {
        let out = analyze_financials(&financials()).expect("a report");
        assert_eq!(
            out["profitability"],
            json!({"gross_margin": "40.00", "net_margin": "12.00", "roe": "15.00", "roa": "6.00"})
        );
        assert_eq!(
            out["liquidity"],
            json!({"current_ratio": "1.50", "quick_ratio": "1.12", "cash_ratio": "0.25",
                   "operating_cash_flow_ratio": "0.62"})
        );
        assert_eq!(
            out["solvency"],
            json!({"debt_to_equity": "1.50", "debt_to_assets": "60.00", "interest_coverage": "3.00"})
        );
        assert_eq!(
            out["efficiency"],
            json!({"asset_turnover": "0.50", "inventory_turnover": "4.00", "receivables_turnover": "5.00",
                   "dso": "73.00"})
        );
        // better in return on equity and in margin, level in the current ratio, worse in what is owed
        assert_eq!(out["overall_score"], "50.00");
        assert_eq!(
            out["benchmark_comparison"]["current_ratio"]["better_than_industry"],
            false
        );
        assert_eq!(
            out["insights"],
            json!([
                "High leverage - debt-to-equity ratio above 1.0",
                "DSO of 73.0 days suggests collection process needs improvement"
            ])
        );
    }

    #[test]
    fn a_ratio_without_its_figures_is_null_and_nothing_is_called_healthy() {
        let out = analyze_financials(&json!({"company_id": "C1"})).expect("a report");
        assert_eq!(out["profitability"]["roe"], Value::Null);
        assert_eq!(out["solvency"]["interest_coverage"], Value::Null);
        assert_eq!(out["overall_score"], Value::Null);
        assert_eq!(out["insights"], json!([]));
        assert_eq!(out["missing_figures"].as_array().map(Vec::len), Some(18));

        // the score is over the averages that were sent
        let mut asked = financials();
        asked["benchmark"] = json!({"industry_avg_roe": "0.12"});
        let out = analyze_financials(&asked).expect("a report");
        assert_eq!(out["overall_score"], "100.00");
    }
}
