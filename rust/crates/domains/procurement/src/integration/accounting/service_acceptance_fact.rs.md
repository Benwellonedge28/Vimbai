<!-- Procurement service acceptance fact contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the service acceptance fact contract for Procurement `integration/accounting`. The planned target `src/integration/accounting/service_acceptance_fact.rs` appears in the pinned master at source line 2023.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Procurement owns prepared sourcing/award evidence; Purchases owns authorized orders, Inventory stock, Budgeting reservations, Payables obligations, Accounting recognition, Ledger Services posting. A workflow result or message cannot substitute for authoritative outcomes. For service acceptance fact use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence

# Integration

~~~text
versioned original owner facts and qualified approved sourcing outcomes
   ↓
Procurement service acceptance fact contract
   ↓
separate domain receipts and qualified handoffs
~~~

# Scalability

No semantic limit is imposed on eligible service acceptance fact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OwnerEvidenceMissing`, `UnqualifiedAuthority`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OwnerRef`, `Scope`, `SourceRevision`, `ApprovalRef`, `ReceiptKind`, `OperationId`, `Amount`, `Currency`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approved award and scoped reservation are present but stock receipt absent. Do not treat inventory or a payable as recognized. Verify each downstream stage from its original owner. Exercise the archived service acceptance fact invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
