# Ownership

This file owns the planned `src/assignments/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate requests, confirmation, release and replacement without owning workforce or equipment authority.

Design-only at the pinned repository revision.

Exact owner placement: `src/assignments/mod.rs`, pinned master line 1328.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate requests, confirmation, release and replacement without owning workforce or equipment authority. Require exact Project/Book scope and applicable `ProjectScope, ResourceRef, SlotRange, Quantity, Cut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Assignment read combines current worker assignment and scoped approval without granting access or booking time.

# Integration

```text
Qualified availability and approved work need
   ↓
Projects assignments/mod
   ↓
Proposed or verified resource coverage
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `IncompatibleUnit, CapacityConflict or UnknownCut`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ProjectScope, ResourceRef, SlotRange, Quantity, Cut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific proposed acceptance (NotRun): Assign test person A to project P but record approved time only for Q. Keep P assignment and no P time charge.

Original acceptance context: Run [PRJ113-01](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-01) plus focused positive and refusal tests for the module rule: Coordinate requests, confirmation, release and replacement without owning workforce or equipment authority. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
