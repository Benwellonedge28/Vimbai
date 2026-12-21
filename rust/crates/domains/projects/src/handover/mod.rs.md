# Ownership

This file owns the planned `src/handover/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate operational transfer and owner acceptance without moving funds, title or responsibility automatically.

Design-only at the pinned repository revision.

[appropriation_control.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/budgeting/src/appropriation_control.rs) owns its appropriation operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) writes its cost entry before updating the job summary, so an observed entry does not alone prove a reconciled job total. [fixed_assets_register.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/fixed_assets_register.rs) exposes separately identified asset operations; a Project delivery label is not a transfer of asset custody or title.

Exact owner placement: `src/handover/mod.rs`, pinned master line 2319.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate operational transfer and owner acceptance without moving funds, title or responsibility automatically. Require exact Project/Book scope and applicable `HandoverId, ItemRevision, ReceiverRef, CustodyRef, ExceptionsCut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Handover requires scoped accepted evidence and separates physical completion or draft date from accepted deliverable records.

# Integration

```text
Released deliverables and accepting party evidence
   ↓
Projects handover/mod
   ↓
Verified transfer status or closure blocker
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `UnconfirmedReceiver, UnacceptedTransfer or OutstandingRequirement`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `HandoverId, ItemRevision, ReceiverRef, CustodyRef, ExceptionsCut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific proposed acceptance (NotRun): Three completion observations and two accepted receipt refs yield two handed over, one outstanding. Replaying first two refs does not increment total.

Original acceptance context: Run [PRJ113-08](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-08) plus focused positive and refusal tests for the module rule: Coordinate operational transfer and owner acceptance without moving funds, title or responsibility automatically. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
