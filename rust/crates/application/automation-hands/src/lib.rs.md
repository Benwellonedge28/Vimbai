# lib.rs design contract

## As built, 2026-12-26

This section describes the current code for the points listed. Everything below it is the earlier design and review history.

| Rule | Where it is tested |
| --- | --- |
| Repeating entries are posted, and a month is left open until they are | `a_month_is_left_open_until_its_repeating_entries_are_posted` |
| A month-end rule closes the last period of the Book that is over by the end of the month | `a_book_whose_year_starts_on_the_15th_closes_what_is_over_by_the_end_of_the_month` |
| `post_depreciation` charges the month in the asset register and posts it to the ledger. Both, or it reports a failure | `a_month_charged_reaches_the_ledger_once` |
| A charge left in the register by an interrupted run is posted by the next one | `a_charge_an_interrupted_run_left_in_the_register_is_posted_by_the_next` |
| A closed month is not charged in the register either | `a_closed_month_is_not_charged_in_the_register_either` |
| `close_period` leaves the month open while its depreciation is not in the accounts, and names the assets | `a_month_is_left_open_until_its_depreciation_is_in_the_accounts` |
| An asset not charged at all holds the month open only while a rule that charges depreciation is on | `closing_first_waits_for_the_depreciation_rule_unless_the_owner_turned_it_off` |
| A run made late is about the month it was due for, not the month it runs in | `apps/worker/tests/month_end.rs`, `months_the_worker_missed_are_made_up_in_order` |
| An asset bought after the month is not charged for it | `a_thing_bought_after_the_month_is_not_charged_for_it` |
| An asset bought after the month does not hold it open | `a_thing_bought_after_the_month_does_not_hold_it_open` |

The result of `post_depreciation` gained `posted` and `total posted`, and `charge` now holds the amount; it was always empty before.
Only automatic closing waits. A person can still close a month by hand.

**Contract:** TRUST9-034 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/application/automation-hands/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose scoped automation hands as adapter to qualified runtime and target authorities; no ambient privilege.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationHandCapabilityMissing produces no effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-034-A1

Disable target operation and prove no dispatch from valid workflow input. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/application/automation-hands/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs). Start at the pinned review anchor **mod standard**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/application/automation-hands/src/lib.rs:16` (`pub mod standard;`): The library declares a standard descriptor module as part of its public facade.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain descriptor module identity and declared schema separately from an actual observed action result; module export cannot establish successful processing.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/application/automation-hands/src/lib.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock descriptor catalogue present and action observation unavailable; expose catalogue ID and action result unresolved without invoking any action.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0660 · rust/crates/application/automation-hands/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs.md)

Source Git blob: c8d6c72af352faa29f7b7e8d9fd4de5960c67125. Companion SHA-256: bc5bd38786f9d71d48ea7b2c8b28a61ea44cac480e69dc3eb906487495323c37.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/Cargo.toml): vimbai_automation_hands. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod standard, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs#L16)
- [const ACTIONS, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs#L25)
- [struct EngineActions, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/lib.rs#L28)

Local test declarations located: 8; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
