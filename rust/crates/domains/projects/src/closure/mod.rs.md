# Ownership

This file owns the planned `src/closure/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Compose qualified operational close, financial exceptions and outstanding warranty/defects; no implicit project closure from completed tasks.

Design-only at the pinned repository revision.

Exact owner placement: `src/closure/mod.rs`, pinned master line 2372.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Compose qualified operational close, financial exceptions and outstanding warranty/defects; no implicit project closure from completed tasks. Require exact Project/Book scope and applicable `HandoverId, ItemRevision, ReceiverRef, CustodyRef, ExceptionsCut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

A closure projection reports unresolved evidence alongside qualified completion and never executes project closure itself.

# Integration

```text
Released deliverables and accepting party evidence
   ↓
Projects closure/mod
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

File-specific proposed acceptance (NotRun): All scheduled items say done but handover evidence absent. Snapshot shows incomplete closure coverage and no effect.

Original acceptance context: Run [PRJ113-08](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-08) plus focused positive and refusal tests for the module rule: Compose qualified operational close, financial exceptions and outstanding warranty/defects; no implicit project closure from completed tasks. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
