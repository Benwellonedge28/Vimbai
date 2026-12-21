# Ownership

This file owns the planned `src/contracts/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Use Contracts as the ownership boundary for contract facts; do not implement amendment, award, invoicing or settlement in Projects.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1506; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Use Contracts as the ownership boundary for contract facts; do not implement amendment, award, invoicing or settlement in Projects. Require exact Project/Book scope and applicable `SourceRef, ItemId, ScopeKey, Revision, AcceptedQuantity`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Keep proposed, delivered and accepted contract quantities tied to the Contracts revision and item reference; a project deliverable update cannot revise the contractual obligation. Explicit child contracts: `acceptance_reference.rs`, `claim_reference.rs`, `contractual_milestone_reference.rs`, `contractual_obligation_reference.rs`, `customer_contract_reference.rs`, `performance_requirement_reference.rs`, `project_contract_reference.rs`, `reconciliation.rs`, `retention_reference.rs`, `statement_of_work_reference.rs`, `subcontract_reference.rs`, `supplier_contract_reference.rs`, `variation_reference.rs`.

# Integration

```text
Approved contract/order references and receiving evidence
   ↓
Projects contracts/mod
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

File-specific acceptance (NotRun): Given detail C rev 3 with 10 units due, 8 observed and 7 accepted, expose these three values separately and retain C rev 3 unchanged.

Run [PRJ113-03](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-03) plus focused positive and refusal tests for the module rule: Use Contracts as the ownership boundary for contract facts; do not implement amendment, award, invoicing or settlement in Projects. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
