<!-- Src Expenses interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `employee_claim_reference.rs`, `expenditure_purpose.rs`, `expense_purchase.rs`, `operating_expense_reference.rs`, `reconciliation.rs`, `reimbursement_reference.rs`, `supporting_evidence.rs`. The pinned owner design declares `src/expenses/mod.rs` at line 967.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `employee_claim_reference.rs`, `expenditure_purpose.rs`, `expense_purchase.rs`, `operating_expense_reference.rs`, `reconciliation.rs`, `reimbursement_reference.rs`, `supporting_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `employee_claim_reference.rs`, `expenditure_purpose.rs`, `expense_purchase.rs`, `operating_expense_reference.rs`, `reconciliation.rs`, `reimbursement_reference.rs`, `supporting_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved claims and Accounting evidence owners
   ↓
Src Expenses interface composition
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by claim and qualified effect ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for claim/line, exact money, scope and independent outcomes. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Received bill versus liability and posting. Record vendor bill USD 100 and a qualified accepted receipt covering USD 75. Independent Accounting qualifies USD 75 as liability; no posting receipt exists and no funds settled. Show 100 billed, 75 qualified liability, 25 unresolved matching, posting unknown. A qualified posting receipt later matches exact original operation and scope, not simply amount. For this module, compare closure over `employee_claim_reference.rs`, `expenditure_purpose.rs`, `expense_purchase.rs`, `operating_expense_reference.rs`, `reconciliation.rs`, `reimbursement_reference.rs`, `supporting_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
