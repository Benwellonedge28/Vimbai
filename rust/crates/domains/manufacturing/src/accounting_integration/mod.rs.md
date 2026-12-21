<!-- Src Accounting Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_reference.rs`, `commitment_receipt.rs`, `financial_status.rs`, `finished_goods_reference.rs`, `loss_reference.rs`, `production_completion_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`, `variance_reference.rs`, `wip_reference.rs`. The pinned owner design declares `src/accounting_integration/mod.rs` at line 1646.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `adjustment_reference.rs`, `commitment_receipt.rs`, `financial_status.rs`, `finished_goods_reference.rs`, `loss_reference.rs`, `material_issue_reference.rs`, `production_completion_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`, `variance_reference.rs`, `wip_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `adjustment_reference.rs`, `commitment_receipt.rs`, `financial_status.rs`, `finished_goods_reference.rs`, `loss_reference.rs`, `production_completion_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`, `variance_reference.rs`, `wip_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved civilian quantities and Accounting/Ledger dispositions
   ↓
Src Accounting Integration interface composition
   ↓
Manufacturing financial evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job, order, approved exact amounts and independent receipt kinds. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Cost line is not aggregate or posting. Given a qualified cost line, an unrefreshed job total and no posting proof, show a line without qualified total or posted status. Receive qualified aggregate later but keep posted unknown; any separate ledger receipt has to match original operation and exact scope. For this module, compare closure over `adjustment_reference.rs`, `commitment_receipt.rs`, `financial_status.rs`, `finished_goods_reference.rs`, `loss_reference.rs`, `production_completion_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`, `variance_reference.rs`, `wip_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
