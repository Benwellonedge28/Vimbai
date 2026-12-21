# Ownership

This file owns the planned `src/materials/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate project material requirements and qualified observations without Inventory state ownership.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1285; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate project material requirements and qualified observations without Inventory state ownership. Require exact Project/Book scope and applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Project material-demand view preserves requested quantity and inventory-confirmed availability independently by item and unit. Explicit child contracts: `bill_of_quantities.rs`, `consumption_reference.rs`, `delivery_reference.rs`, `material_reference.rs`, `material_requirement.rs`, `material_schedule.rs`, `procurement_request_reference.rs`, `quantity_requirement.rs`, `reconciliation.rs`, `reservation_reference.rs`, `return_reference.rs`, `shortage_detection.rs`, `waste_reference.rs`.

# Integration

```text
Equipment/Inventory owner state and project usage
   ↓
Projects materials/mod
   ↓
Scoped asset/material assignment or evidence view
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `UnavailableAsset, UnverifiedReturn or WrongUnit`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific acceptance (NotRun): Given demand 10 metres and confirmed available 6 metres, retain both quantities and shortfall 4 metres as a planning observation; inventory unchanged.

Run [PRJ113-04](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-04) plus focused positive and refusal tests for the module rule: Coordinate project material requirements and qualified observations without Inventory state ownership. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
