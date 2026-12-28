# standard.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The rules are due by the clock of the Book | `a_month_ends_when_it_ends_where_the_business_is` in `rust/apps/worker/tests/month_end.rs` |
| The first repeating entry gives the Book a daily rule that posts them, once | `rent_is_posted_every_month_before_the_month_is_closed` in `rust/apps/worker/tests/month_end.rs` |

**Contract:** TRUST9-035 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/application/automation-hands/src/standard.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind qualified action intent to exact scope and target, retaining original identity through durable disposition lookup.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationActionOwnerUnavailable does not execute substitute operation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-035-A1

Lose response after possible owner effect; original lookup only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/application/automation-hands/src/standard.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs). Start at the pinned review anchor **fn standard_rules**, line 31; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/application/automation-hands/src/standard.rs:31` (`pub fn standard_rules(now: f64) -> Vec<Value> {`): The standard-rules entry point returns a collection of rule definitions from its time input.

Revision 72 source evidence: Pinned source rust/crates/application/automation-hands/src/standard.rs (blob 9226149c9a5676aafa4f9948776ac5c148de7c3b): The Automation Hands crate has a separate standard handler module at the pin, alongside its crate entry.

Required behavior: Treat each registered action as scoped and versioned; simulation must use fixture ports and real action completion comes from the owner.

Revision 40 source observation at 2187ba166dcc (blob 9226149c9a5676aafa4f9948776ac5c148de7c3b): Standard rules provision depreciation and period close and tests preserve customized edits.

Proposed protected behavior: Retain defaults on compatibility, but protected activation must check current Book authority and explicit policy; avoid auto-overwriting adopted revision at reinstall.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Preserve catalogue snapshot time and stable descriptor identity independently of any active schedule or observed execution; generating descriptions alone is not execution proof.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/application/automation-hands/src/standard.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Create two isolated mock descriptor inventories tied to different input times; preserve both catalogue metadata snapshots and no active schedule or run result.

Proposed acceptance IDs RQ04, RQ07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.

WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing. WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---

[Original pinned companion retained verbatim above.]

---

# F0661 · rust/crates/application/automation-hands/src/standard.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs.md)

Source Git blob: 9226149c9a5676aafa4f9948776ac5c148de7c3b. Companion SHA-256: 5460b1f31c1deed9bb73bedb2df5410f6f4d0a0e74a08ed42c032e64454df75d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/Cargo.toml): vimbai_automation_hands. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn standard_rules, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs#L31)
- [fn install_standard_rules, L66](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs#L66)
- [mod tests, L93](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/automation-hands/src/standard.rs#L93)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 72: Business execution evidence

Pinned source rust/crates/application/automation-hands/src/standard.rs (blob 9226149c9a5676aafa4f9948776ac5c148de7c3b): The Automation Hands crate has a separate standard handler module at the pin, alongside its crate entry.

Proposed: Treat each registered action as scoped and versioned; simulation must use fixture ports and real action completion comes from the owner.

Acceptance: WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing. WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.
