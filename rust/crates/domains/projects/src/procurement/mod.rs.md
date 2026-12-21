# Ownership

This file owns the planned `src/procurement/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Expose project procurement dependencies while purchase execution and supplier authority remain in their existing domains.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1481; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Expose project procurement dependencies while purchase execution and supplier authority remain in their existing domains. Require exact Project/Book scope and applicable `SourceRef, ItemId, ScopeKey, Revision, AcceptedQuantity`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Link project item requests and received procurement evidence to the original item and scope; no purchase or payable is inferred from a project request. Explicit child contracts: `delivery_reference.rs`, `inspection_reference.rs`, `procurement_delay.rs`, `procurement_dependency.rs`, `procurement_plan_reference.rs`, `procurement_requirement.rs`, `procurement_schedule.rs`, `purchase_order_reference.rs`, `reconciliation.rs`, `requisition_reference.rs`, `supplier_reference.rs`, `tender_reference.rs`.

# Integration

```text
Approved contract/order references and receiving evidence
   ↓
Projects procurement/mod
   ↓
Contract or procurement project view
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `StaleSource, PendingAcceptance or LineMismatch`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `SourceRef, ItemId, ScopeKey, Revision, AcceptedQuantity` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific acceptance (NotRun): Given request Q for 10 clips and owner evidence 6 accepted, show request 10 and accepted 6, remaining 4, and no payable produced.

Run [PRJ113-03](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-03) plus focused positive and refusal tests for the module rule: Expose project procurement dependencies while purchase execution and supplier authority remain in their existing domains. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
