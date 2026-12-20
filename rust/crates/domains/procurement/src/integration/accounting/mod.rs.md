<!-- Src Integration Accounting composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `purchase_fact.rs`, `receipt_fact.rs`, `recognition_outcome.rs`, `return_fact.rs`, `service_acceptance_fact.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2020.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Procurement owns prepared sourcing/award evidence; Purchases owns authorized orders, Inventory stock, Budgeting reservations, Payables obligations, Accounting recognition, Ledger Services posting. A workflow result or message cannot substitute for authoritative outcomes. Expose the mapped child interfaces: `purchase_fact.rs`, `receipt_fact.rs`, `recognition_outcome.rs`, `return_fact.rs`, `service_acceptance_fact.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Preserve child authority for `purchase_fact.rs`, `receipt_fact.rs`, `recognition_outcome.rs`, `return_fact.rs`, `service_acceptance_fact.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
versioned original owner facts and qualified approved sourcing outcomes
   ↓
Src Integration Accounting composition contract
   ↓
separate domain receipts and qualified handoffs
~~~

# Scalability

No semantic limit is imposed on eligible integration / accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `UnqualifiedAuthority`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Scope`, `SourceRevision`, `ApprovalRef`, `ReceiptKind`, `OperationId`, `Amount`, `Currency`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** An approved award and scoped reservation are present but stock receipt absent. Do not treat inventory or a payable as recognized. Verify each downstream stage from its original owner. Independently exercise the boundary with `purchase_fact.rs`, `receipt_fact.rs`, `recognition_outcome.rs`, `return_fact.rs`, `service_acceptance_fact.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
