# Ownership

This file owns the planned `src/resources/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate project resource demand, reservation and utilization through responsible owners and no spending execution.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1194; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate project resource demand, reservation and utilization through responsible owners and no spending execution. Require exact Project/Book scope and applicable `ProjectScope, ResourceRef, SlotRange, Quantity, Cut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Resource demand, reservation reference and independently observed use maintain exact quantities at separately identified cuts. Explicit child contracts: `reconciliation.rs`, `resource_allocation.rs`, `resource_availability.rs`, `resource_breakdown_structure.rs`, `resource_calendar_reference.rs`, `resource_category.rs`, `resource_conflict.rs`, `resource_constraint.rs`, `resource_pool_reference.rs`, `resource_reference.rs`, `resource_release.rs`, `resource_request.rs`, `resource_requirement.rs`, `resource_reservation.rs`, `resource_substitution.rs`, `resource_utilisation.rs`.

# Integration

```text
Qualified availability and approved work need
   ↓
Projects resources/mod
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

File-specific acceptance (NotRun): Given demand 12 hours, reservation 8 and actual use observation 5, show 12 requested, 8 reserved, 5 observed, with no spending outcome.

Run [PRJ113-01](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-01) plus focused positive and refusal tests for the module rule: Coordinate project resource demand, reservation and utilization through responsible owners and no spending execution. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
