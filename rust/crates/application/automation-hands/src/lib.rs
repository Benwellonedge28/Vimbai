//! What an automation step actually does in a Book.
//!
//! A rule is a description: steps, their order, and the action each one names. This crate is the hands. It answers the
//! actions that are the clock's own work - charging a month's depreciation, posting what comes back by itself, closing a month - and it
//! refuses everything else by name, because a step nothing can do must not be recorded as done.
//!
//! Two rules shape every action here:
//!
//! 1. **A refusal is a sentence, never a silent skip.** A run that stops says which step and why, in words a person can
//!    act on: "No asset is registered and held, so there is nothing to depreciate for 2026-11."
//! 2. **Doing it twice is refused, not repeated.** Depreciation already charged for a month is not charged again, and a
//!    month already closed is not closed again; both are answered as already done. That is what makes it safe for the
//!    worker to resume a run it claimed before a crash: it finishes the work that is left and cannot double it.
//! 3. **A month is not closed over its own depreciation.** A charge is made when it is in the ledger, not when the asset
//!    register has it, and a month closed too early would refuse the entry. So closing waits, and says what for.
#![forbid(unsafe_code)]

pub mod standard;

use automation::handler::{ActionRequest, StepHandler};
use common::dates::{month_before, written_at};
use serde_json::{json, Value};
use store::read::field;
use store::{BookScope, Graph, StoreError};
use vimbai_books::configuration::time_zone::seconds_ahead;

/// The actions this runner knows. A person choosing an action for a step is told these, rather than finding out when the
/// rule runs that nothing can do what they asked.
pub const ACTIONS: [&str; 3] = [
    "post_depreciation",
    "post_repeating_entries",
    "close_period",
];

/// A moment moved to the clock of the Book. A rule of the calendar, such as the first of a month, is due by this clock.
pub fn on_the_clock(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    moment: f64,
) -> Result<f64, StoreError> {
    let seconds = common::temporal::Instant::from_unix_seconds(moment.floor() as i64)
        .map_err(|_| StoreError::Graph("the clock of this computer gives no day".into()))?;
    Ok(moment + seconds_ahead(graph, scope, seconds)? as f64)
}

/// The hands a rule is given, bound to one Book and one instant.
pub struct EngineActions<'a, G: Graph + ?Sized> {
    graph: &'a G,
    scope: &'a BookScope,
    /// The instant the run is happening. An action that needs a period takes it from here when the step does not name
    /// one, which is what "automatic" means: the rule says what, the clock says when.
    now: f64,
    /// When the work was due by the Book's clock, which is what decides the month it is about. A run the worker makes up
    /// late is still about the month it was due for. Nothing for a run that a person starts, which is about now.
    due: Option<f64>,
}

impl<'a, G: Graph + ?Sized> EngineActions<'a, G> {
    pub fn new(graph: &'a G, scope: &'a BookScope, now: f64) -> Self {
        Self {
            graph,
            scope,
            now,
            due: None,
        }
    }

    /// The hands of a run happening at `now` that was due at `due` by the clock of the Book.
    pub fn late(graph: &'a G, scope: &'a BookScope, now: f64, due: f64) -> Self {
        Self {
            graph,
            scope,
            now,
            due: Some(due),
        }
    }

    /// The month this run was due in, as the engine writes a period.
    fn month_due(&self) -> Result<String, String> {
        Ok(written_at(self.when_due()?).chars().take(7).collect())
    }

    /// Now, by the clock of the Book.
    fn clock(&self) -> Result<f64, String> {
        on_the_clock(self.graph, self.scope, self.now).map_err(|error| error.to_string())
    }

    fn when_due(&self) -> Result<f64, String> {
        self.due.map_or_else(|| self.clock(), Ok)
    }

    /// The day this run falls on, as the engine writes a date.
    fn day_now(&self) -> Result<String, String> {
        Ok(written_at(self.clock()?).chars().take(10).collect())
    }

    /// The period a step asks for: the month it names, the month that just ended, or the month the run was due in.
    ///
    /// "last_month" exists because that is what a month-end rule means: a rule that fires on the first of December is
    /// charging November, and saying so in the rule keeps the rule honest about which month it is about.
    fn period_of(&self, request: &ActionRequest<'_>) -> Result<String, String> {
        Ok(match request.setting("period").as_str() {
            "" => self.month_due()?,
            "last_month" => month_before(self.when_due()?),
            named => named.to_string(),
        })
    }

    /// The assets whose depreciation for a month is not in the ledger yet, by name.
    ///
    /// A charge the register recorded and nobody posted always counts. An asset with no charge at all counts only while
    /// the Book has a rule that charges depreciation: a Book whose owner turned that rule off has decided otherwise.
    fn depreciation_waiting(&self, period: &str) -> Result<Vec<String>, StoreError> {
        let recorded = accounting::depreciation::rows_for(self.graph, self.scope, period)?;
        let assets =
            assets::fixed_assets_register::list_assets(self.graph, self.scope, None, None, None)?;
        let assets = assets.as_array().cloned().unwrap_or_default();
        let rules = automation::automations::automations(
            self.graph,
            self.scope,
            &json!({"enabled": true}),
        )?;
        let charging = rules.as_array().is_some_and(|rules| {
            rules.iter().any(|rule| {
                rule["enabled"] == json!(true)
                    && rule["steps"].as_array().is_some_and(|steps| {
                        steps
                            .iter()
                            .any(|step| step["action"] == json!("post_depreciation"))
                    })
            })
        });

        let mut waiting = Vec::new();
        for asset in &assets {
            let id = field(asset, "id");
            let mut rows = recorded
                .iter()
                .filter(|row| field(row, "asset_id") == id)
                .peekable();
            let owed = if rows.peek().is_some() {
                let mut owed = false;
                for row in rows {
                    owed |= accounting::depreciation::is_waiting(row)?;
                }
                owed
            } else {
                charging && field(asset, "status") == "active" && !bought_after(asset, period)
            };
            if owed {
                waiting.push(name_of(asset));
            }
        }
        Ok(waiting)
    }

    /// Charge one month's depreciation for every asset the Book still holds, and post it to the ledger.
    ///
    /// One asset is not allowed to stop the others: a register of ten vans should not go uncharged because one of them
    /// was disposed of without being marked. Each refusal is counted, and the run is only stopped when something is
    /// wrong that a person has to fix, in which case the sentence names it.
    fn post_depreciation(&self, request: &ActionRequest<'_>) -> Result<Value, String> {
        let period = self.period_of(request)?;
        if period.len() != 7 || !period.contains('-') {
            return Err(format!(
                "A period reads as a month: write it like 2026-11, the year and then the month; got \"{period}\"."
            ));
        }

        let held = assets::fixed_assets_register::list_assets(
            self.graph,
            self.scope,
            None,
            Some("active"),
            None,
        )
        .map_err(|error| format!("The asset register could not be read: {error}"))?;
        let rows = held.as_array().cloned().unwrap_or_default();
        // read before anything is charged: an asset whose last charge used it up is no longer active, and its charge
        // may still be waiting from a run that was interrupted
        let recorded = accounting::depreciation::rows_for(self.graph, self.scope, &period)
            .map_err(|error| format!("The recorded depreciation could not be read: {error}"))?;
        if rows.is_empty() && recorded.is_empty() {
            // nothing to charge is a state, not a fault: the Book holds no asset, so the month costs nothing and the run
            // says so instead of failing every month on a Book that has never bought anything
            return Ok(json!({
                "period": period,
                "charged": 0,
                "already charged": 0,
                "note": "No asset is registered and held, so nothing was written off.",
            }));
        }

        // in a closed month the charge could be recorded but never posted, so it is not recorded either
        let closed =
            accounting::periods::refusal_for(self.graph, self.scope, &format!("{period}-01"))
                .map_err(|error| format!("The closed months could not be read: {error}"))?;

        let mut charged: Vec<Value> = Vec::new();
        let mut already: Vec<String> = Vec::new();
        let mut failed: Vec<String> = Vec::new();
        let mut later = 0;
        for asset in &rows {
            let id = field(asset, "id");
            let name = name_of(asset);
            // a thing bought after the month ended has no wear in it
            if bought_after(asset, &period) {
                later += 1;
                continue;
            }
            if recorded.iter().any(|row| field(row, "asset_id") == id) {
                already.push(name);
                continue;
            }
            if let Some(refusal) = &closed {
                failed.push(format!("{name}: {refusal}"));
                continue;
            }
            match assets::fixed_assets_register::depreciate(self.graph, self.scope, id, &period) {
                Ok(entry) => charged.push(json!({
                    "asset": name,
                    "charge": entry.get("depreciation_amount").cloned().unwrap_or(Value::Null),
                })),
                // the register refuses a second charge for the same month, which is how a resumed run stays honest
                Err(StoreError::Invalid(reason)) if reason.contains("already recorded") => {
                    already.push(name)
                }
                Err(other) => failed.push(format!("{name}: {other}")),
            }
        }

        // what is in the register goes to the ledger now, including what an interrupted run left behind, and including
        // the charges that were made when another asset was refused
        let posted = self.post_recorded(&period);

        if !failed.is_empty() {
            if let Err(reason) = posted {
                failed.push(reason);
            }
            return Err(format!(
                "Depreciation for {period} was charged on {} asset(s) and refused on {}: {}",
                charged.len(),
                rows.len() - charged.len() - already.len() - later,
                failed.join("; ")
            ));
        }
        let posted = posted?;

        Ok(json!({
            "period": period,
            "charged": charged.len(),
            "already charged": already.len(),
            "assets": charged,
            "posted": posted["posted"].as_array().map_or(0, Vec::len),
            "total posted": posted["total"],
        }))
    }

    /// Post the month's recorded charges. The accounting domain posts each once and refuses a closed month.
    fn post_recorded(&self, period: &str) -> Result<Value, String> {
        let recorded = accounting::depreciation::rows_for(self.graph, self.scope, period)
            .map_err(|error| format!("The recorded depreciation could not be read: {error}"))?;
        if recorded.is_empty() {
            return Ok(json!({ "posted": [], "total": "0.00" }));
        }
        accounting::depreciation::post_month(
            self.graph,
            self.scope,
            &json!({ "period": period, "created_at": written_at(self.now) }),
        )
        .map_err(|error| {
            format!("Depreciation for {period} is in the asset register but not in the accounts: {error}")
        })
    }

    /// Post every repeating entry that is due. One that cannot be posted is told, and the others are posted all the same.
    fn post_repeating_entries(&self) -> Result<Value, String> {
        let made = accounting::repeating_entries::post_due(
            self.graph,
            self.scope,
            &self.day_now()?,
            &written_at(self.now),
        )
        .map_err(|error| format!("The repeating entries could not be posted: {error}"))?;
        let count = made["posted"].as_array().map_or(0, Vec::len);
        let waiting: Vec<String> = made["waiting"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| {
                let (what, day) = (field(one, "description"), field(one, "date"));
                format!("{what} of {day}: {}", field(one, "why"))
            })
            .collect();
        if !waiting.is_empty() {
            return Err(format!(
                "{count} repeating entries were posted and {} wait. {}",
                waiting.len(),
                waiting.join("; ")
            ));
        }
        Ok(json!({
            "posted": count,
            "entries": made["posted"],
            // every day without an entry is no news
            "nothing_happened": count == 0,
        }))
    }

    /// Close a month.
    ///
    /// A month that is already closed is not an error: the run asked for a state, and the Book is in it. Anything else
    /// the periods module refuses is passed on as the reason the run stopped.
    fn close_period(&self, request: &ActionRequest<'_>) -> Result<Value, String> {
        let period = self.period_of(request)?;
        // the rule names a month; in a Book whose year starts on another day, what is over by then ends some days earlier
        let period = match accounting::periods::period_ending_by(self.graph, self.scope, &period) {
            Ok(days) => common::dates::period_name(days),
            Err(StoreError::Invalid(_)) => period,
            Err(error) => {
                return Err(format!(
                    "The periods of the Book could not be read: {error}"
                ))
            }
        };
        let closes_on = {
            let said = request.setting("closes_on");
            if said.is_empty() {
                self.day_now()?
            } else {
                said
            }
        };
        // a month already closed is answered below as closed, whatever is waiting: refusing it now would help nobody
        let closed = accounting::periods::closed_months(self.graph, self.scope)
            .map_err(|error| format!("The closed months could not be read: {error}"))?;
        // a month's depreciation is dated on its last day, so what matters is the month that ends inside the period
        let charged = common::dates::period_days(&period)
            .and_then(common::dates::month_ending_in)
            .filter(|_| !closed.contains(&period));
        if let Some(month) = charged {
            let waiting = self
                .depreciation_waiting(&month)
                .map_err(|error| format!("The month's depreciation could not be read: {error}"))?;
            if !waiting.is_empty() {
                return Err(format!(
                    "{period} was left open because its depreciation is not in the accounts yet for {}. Post it, then \
                     close the month.",
                    waiting.join(", ")
                ));
            }
        }
        if let Some(days) =
            common::dates::period_days(&period).filter(|_| !closed.contains(&period))
        {
            let waiting = accounting::repeating_entries::waiting_in(
                self.graph,
                self.scope,
                days,
                &self.day_now()?,
            )
            .map_err(|error| format!("The repeating entries could not be read: {error}"))?;
            if !waiting.is_empty() {
                return Err(format!(
                    "{period} was left open because these repeating entries are not in the accounts yet: {}. Post them or \
                     leave them out, then close the month.",
                    waiting.join(", ")
                ));
            }
        }
        use accounting::periods::AutomaticClose;
        match accounting::periods::close_automatically(self.graph, self.scope, &period, &closes_on)
        {
            Ok(AutomaticClose::Closed(closed)) => Ok(json!({
                "period": period,
                "closed": true,
                "outcome": "closed",
                "closed_on": closes_on,
                "record": closed,
            })),
            Ok(AutomaticClose::AlreadyClosed { closes_on }) => Ok(json!({
                "period": period,
                "closed": true,
                "outcome": "already_closed",
                "already closed": true,
                "closed_on": closes_on,
            })),
            // a person reopened this month; the clock says so and leaves it open
            Ok(AutomaticClose::HeldOpen {
                reopened_on,
                reason,
                record_id,
            }) => Ok(json!({
                "period": period,
                "closed": false,
                "outcome": "held_open",
                "reopened_on": reopened_on,
                "reopen_reason": reason,
                "reopening": record_id,
            })),
            Err(other) => Err(format!("{period} could not be closed: {other}")),
        }
    }
}

/// Whether an asset came into the business after a month had ended.
fn bought_after(asset: &Value, period: &str) -> bool {
    field(asset, "acquisition_date")
        .get(..7)
        .is_some_and(|month| month > period)
}

/// What a person calls an asset, or its id when it was never named.
fn name_of(asset: &Value) -> String {
    let name = field(asset, "asset_name");
    if name.is_empty() {
        field(asset, "id")
    } else {
        name
    }
    .to_string()
}

impl<G: Graph + ?Sized> StepHandler for EngineActions<'_, G> {
    fn act(&self, request: &ActionRequest<'_>) -> Result<Value, String> {
        match request.action {
            "post_depreciation" => self.post_depreciation(request),
            "post_repeating_entries" => self.post_repeating_entries(),
            "close_period" => self.close_period(request),
            other => Err(format!(
                "Nothing here can do \"{other}\", so step {} was not taken. An action is one of {}.",
                request.step_id,
                ACTIONS.join(", ")
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use store::fake::MemoryGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    /// 2026-11-18T09:00:00Z
    fn november() -> f64 {
        1_794_992_400.0
    }

    fn asset(graph: &MemoryGraph, code: &str, cost: &str) -> Value {
        assets::fixed_assets_register::create_asset(
            graph,
            &scope(),
            &json!({
                "asset_code": code,
                "asset_name": format!("Van {code}"),
                "category": "vehicles",
                "acquisition_cost": cost,
                "acquisition_date": "2026-01-01",
                "useful_life_years": 10,
                "salvage_value": "0",
                "depreciation_method": "straight_line",
            }),
        )
        .expect("an asset")
    }

    /// A Book with the chart a business opens with, which has the two accounts depreciation needs.
    fn business() -> MemoryGraph {
        let graph = MemoryGraph::new();
        accounting::chart::seed_opening_chart(&graph, &scope(), "business").expect("a chart");
        graph
    }

    fn journals(graph: &MemoryGraph) -> usize {
        store::Records::new(graph, store::JOURNAL_ENTRY)
            .list(&scope(), 100)
            .expect("entries")
            .len()
    }

    fn act(graph: &MemoryGraph, action: &str, params: Value) -> Result<Value, String> {
        let book = scope();
        EngineActions::new(graph, &book, november()).act(&request(action, &params))
    }

    #[test]
    fn a_month_charged_reaches_the_ledger_once() {
        let graph = business();
        asset(&graph, "V1", "120000");
        let first = act(&graph, "post_depreciation", json!({})).expect("charged");
        assert_eq!(first["posted"], json!(1));
        assert_eq!(first["total posted"], json!("1000.00"));
        assert_eq!(first["assets"][0]["charge"], json!("1000.000000"));
        let again = act(&graph, "post_depreciation", json!({})).expect("a repeat");
        assert_eq!(again["posted"], json!(0));
        assert_eq!(journals(&graph), 1);
    }

    #[test]
    fn a_charge_an_interrupted_run_left_in_the_register_is_posted_by_the_next() {
        let graph = business();
        // its one month of life uses it up, so it is no longer an active asset when the run resumes
        let van = asset(&graph, "V1", "120000");
        let id = field(&van, "id").to_string();
        store::Records::new(&graph, store::FIXED_ASSET)
            .update(
                &scope(),
                &id,
                &json!({"accumulated_depreciation": "119500", "net_book_value": "500"}),
            )
            .expect("nearly worn out");
        assets::fixed_assets_register::depreciate(&graph, &scope(), &id, "2026-11")
            .expect("charged, and then the run stopped");
        assert_eq!(journals(&graph), 0);

        let resumed = act(&graph, "post_depreciation", json!({})).expect("resumed");
        assert_eq!(resumed["charged"], json!(0));
        assert_eq!(resumed["posted"], json!(1));
        assert_eq!(resumed["total posted"], json!("500.00"));
    }

    #[test]
    fn a_month_is_left_open_until_its_depreciation_is_in_the_accounts() {
        // charged by the day, and with no life to spread the cost over: the register cannot say what a month costs
        let graph = business();
        let van = asset(&graph, "V1", "120000");
        let assets = store::Records::new(&graph, store::FIXED_ASSET);
        let id = field(&van, "id");
        assets
            .update(
                &scope(),
                id,
                &json!({"depreciation_method": "time_based", "useful_life_years": 0}),
            )
            .expect("a van nobody finished describing");
        standard::install_standard_rules(&graph, &scope(), november()).expect("rules");
        let refused = act(&graph, "post_depreciation", json!({})).expect_err("no life");
        assert!(refused.contains("no useful life"), "{refused}");
        let waits = act(&graph, "close_period", json!({})).expect_err("waits");
        assert!(waits.contains("Van V1"), "{waits}");
        assert!(accounting::periods::closed_months(&graph, &scope())
            .expect("months")
            .is_empty());

        // once the asset is described the same two actions finish the month
        assets
            .update(&scope(), id, &json!({"useful_life_years": 10}))
            .expect("a life");
        act(&graph, "post_depreciation", json!({})).expect("posted");
        act(&graph, "close_period", json!({})).expect("closed");
        assert_eq!(journals(&graph), 1);
    }

    #[test]
    fn a_thing_bought_after_the_month_is_not_charged_for_it() {
        let graph = business();
        asset(&graph, "V1", "120000");
        let answered = act(&graph, "post_depreciation", json!({"period": "2025-12"})).expect("ran");
        assert_eq!(answered["charged"], json!(0));
        assert_eq!(journals(&graph), 0);
    }

    #[test]
    fn closing_first_waits_for_the_depreciation_rule_unless_the_owner_turned_it_off() {
        let graph = business();
        asset(&graph, "V1", "120000");
        standard::install_standard_rules(&graph, &scope(), november()).expect("rules");
        act(&graph, "close_period", json!({})).expect_err("the charge has not been made");

        let rules =
            automation::automations::automations(&graph, &scope(), &json!({})).expect("rules");
        let rule = rules
            .as_array()
            .expect("rules")
            .iter()
            .find(|rule| rule["steps"][0]["action"] == json!("post_depreciation"))
            .expect("the depreciation rule");
        automation::automations::toggle_automation(&graph, &scope(), field(rule, "id"), november())
            .expect("off");
        act(&graph, "close_period", json!({})).expect("the owner's choice");
    }

    #[test]
    fn a_thing_bought_after_the_month_does_not_hold_it_open() {
        let graph = business();
        asset(&graph, "V1", "120000");
        standard::install_standard_rules(&graph, &scope(), november()).expect("rules");
        act(&graph, "close_period", json!({"period": "2025-12"})).expect("closed");
    }

    #[test]
    fn a_closed_month_is_not_charged_in_the_register_either() {
        let graph = business();
        act(&graph, "close_period", json!({})).expect("closed");
        let van = asset(&graph, "V1", "120000");
        let refused = act(&graph, "post_depreciation", json!({})).expect_err("closed");
        assert!(refused.contains("2026-11 is closed"), "{refused}");
        let entries =
            assets::fixed_assets_register::list_entries(&graph, &scope(), field(&van, "id"))
                .expect("entries");
        assert_eq!(entries, json!([]));
    }

    fn step(action: &str, params: Value) -> Value {
        json!({"step_id": "s1", "step_name": action, "action": action, "params": params})
    }

    fn request<'a>(action: &'a str, params: &'a Value) -> ActionRequest<'a> {
        ActionRequest {
            run_id: "run-r1-1763456400",
            step_id: "s1",
            action,
            params,
        }
    }

    #[test]
    fn a_month_of_depreciation_is_written_off_every_asset_held() {
        let graph = business();
        asset(&graph, "V1", "120000");
        asset(&graph, "V2", "60000");
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());

        let params = step("post_depreciation", json!({}));
        let answered = hands
            .act(&request("post_depreciation", &params["params"]))
            .expect("the month is charged");
        assert_eq!(answered["period"], json!("2026-11"));
        assert_eq!(answered["charged"], json!(2));
        assert_eq!(answered["already charged"], json!(0));

        // and the register now says so, which is the only proof that matters
        let charged = assets::fixed_assets_register::list_assets(
            &graph,
            &scope(),
            None,
            Some("active"),
            None,
        )
        .expect("assets");
        let written_down: i64 = charged
            .as_array()
            .expect("assets")
            .iter()
            .map(|row| {
                row.get("accumulated_depreciation")
                    .and_then(Value::as_str)
                    .unwrap_or("0")
                    .parse::<common::Money>()
                    .map_or(0, |value| i64::from(value > common::Money::zero()))
            })
            .sum();
        assert_eq!(written_down, 2);
    }

    #[test]
    fn a_month_already_charged_is_not_charged_again() {
        let graph = business();
        asset(&graph, "V1", "120000");
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step("post_depreciation", json!({}));
        hands
            .act(&request("post_depreciation", &params["params"]))
            .expect("first charge");

        // a resumed run walks the same step again; the register refuses the second charge and the run says so plainly
        let again = hands
            .act(&request("post_depreciation", &params["params"]))
            .expect("a repeat is not a failure");
        assert_eq!(again["charged"], json!(0));
        assert_eq!(again["already charged"], json!(1));
        let held = assets::fixed_assets_register::list_assets(&graph, &scope(), None, None, None)
            .expect("assets");
        let row = held.as_array().expect("assets")[0].clone();
        let charged_entries = assets::fixed_assets_register::list_entries(
            &graph,
            &scope(),
            row.get("id").and_then(Value::as_str).unwrap_or_default(),
        )
        .expect("entries");
        assert_eq!(charged_entries.as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn a_register_with_nothing_in_it_is_answered_rather_than_failed() {
        // a Book that has never bought an asset should not fail its month-end rule every month: nothing to charge is a
        // state, and the run says which state it found
        let graph = MemoryGraph::new();
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step("post_depreciation", json!({}));
        let answered = hands
            .act(&request("post_depreciation", &params["params"]))
            .expect("an empty register is not a fault");
        assert_eq!(answered["charged"], json!(0));
        assert_eq!(answered["period"], json!("2026-11"));
        assert!(answered["note"]
            .as_str()
            .unwrap_or_default()
            .contains("No asset is registered"));
    }

    #[test]
    fn a_month_end_rule_charges_the_month_that_just_ended() {
        // a rule that fires on the first of December is charging November, and the rule says so in one word
        let graph = MemoryGraph::new();
        let book = scope();
        let first_of_december = common::dates::first_of_next_month(november());
        let hands = EngineActions::new(&graph, &book, first_of_december);
        let params = step("post_depreciation", json!({"period": "last_month"}));
        let answered = hands
            .act(&request("post_depreciation", &params["params"]))
            .expect("the month before is charged");
        assert_eq!(answered["period"], json!("2026-11"));
    }

    #[test]
    fn a_period_that_is_not_a_month_is_refused() {
        let graph = business();
        asset(&graph, "V1", "120000");
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step("post_depreciation", json!({"period": "2026"}));
        let refused = hands
            .act(&request("post_depreciation", &params["params"]))
            .expect_err("a year is not a month");
        assert!(refused.contains("write it like 2026-11"), "{refused}");
    }

    #[test]
    fn a_month_is_left_open_until_its_repeating_entries_are_posted() {
        let graph = business();
        let accounts = accounting::ledger_book::list_accounts(&graph, &scope()).expect("accounts");
        let of = |kind: &str| {
            let mut rows = accounts.as_array().expect("rows").iter();
            let row = rows.find(|row| field(row, "account_type").eq_ignore_ascii_case(kind));
            field(row.expect("an account"), "account_number").to_owned()
        };
        let rent = json!({
            "description": "Rent", "unit": "month", "first_date": "2026-10-31",
            "lines": [
                {"account_number": of("expense"), "debit": "750.00", "credit": "0"},
                {"account_number": of("asset"), "debit": "0", "credit": "750.00"},
            ],
        });
        accounting::repeating_entries::create(&graph, &scope(), &rent, "2026-10-01").expect("kept");
        let october = json!({"period": "2026-10"});
        let refused = act(&graph, "close_period", october.clone()).expect_err("waits");
        assert!(refused.contains("Rent of 2026-10-31"), "{refused}");

        let posted = act(&graph, "post_repeating_entries", json!({})).expect("posted");
        assert_eq!(posted["posted"], json!(1));
        let again = act(&graph, "post_repeating_entries", json!({})).expect("nothing");
        assert_eq!(again["nothing_happened"], json!(true));
        act(&graph, "close_period", october).expect("closed");
        assert_eq!(journals(&graph), 1);
    }

    #[test]
    fn a_month_is_closed_once_and_closing_it_again_is_answered_not_repeated() {
        let graph = MemoryGraph::new();
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step(
            "close_period",
            json!({"period": "2026-10", "closes_on": "2026-11-18"}),
        );
        let closed = hands
            .act(&request("close_period", &params["params"]))
            .expect("the month closes");
        assert_eq!(closed["closed"], json!(true));
        assert_eq!(closed["already closed"], Value::Null);

        let again = hands
            .act(&request("close_period", &params["params"]))
            .expect("a closed month is not a failure");
        assert_eq!(again["already closed"], json!(true));

        let months = accounting::periods::list_periods(&graph, &scope()).expect("periods");
        assert_eq!(months["closed_months"].as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn a_book_whose_year_starts_on_the_15th_closes_what_is_over_by_the_end_of_the_month() {
        let graph = MemoryGraph::new();
        let book = scope();
        let year = json!({"first_month": 7, "day": 15});
        accounting::periods::fiscal_year::change_financial_year(&graph, &book, &year, "2026-11-18")
            .expect("set");
        let hands = EngineActions::new(&graph, &book, november());
        let params = step("close_period", json!({"period": "2026-10"}));
        for _ in 0..2 {
            let answer = hands
                .act(&request("close_period", &params["params"]))
                .expect("closed");
            assert_eq!(answer["period"], json!("2026-09-15/2026-10-14"));
        }
    }

    #[test]
    fn a_month_that_has_not_started_is_refused_by_the_periods_module_and_says_why() {
        let graph = MemoryGraph::new();
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step(
            "close_period",
            json!({"period": "2027-03", "closes_on": "2026-11-18"}),
        );
        let refused = hands
            .act(&request("close_period", &params["params"]))
            .expect_err("a future month cannot close");
        assert!(refused.contains("2027-03"), "{refused}");
        assert!(refused.contains("could not be closed"), "{refused}");
    }

    #[test]
    fn an_action_nothing_can_do_is_refused_naming_the_ones_that_work() {
        let graph = MemoryGraph::new();
        let book = scope();
        let hands = EngineActions::new(&graph, &book, november());
        let params = step("post_payroll", json!({}));
        let refused = hands
            .act(&request("post_payroll", &params["params"]))
            .expect_err("nothing here posts payroll");
        assert!(
            refused.contains("Nothing here can do \"post_payroll\""),
            "{refused}"
        );
        assert!(refused.contains("post_depreciation"), "{refused}");
        assert!(refused.contains("close_period"), "{refused}");
    }
}
