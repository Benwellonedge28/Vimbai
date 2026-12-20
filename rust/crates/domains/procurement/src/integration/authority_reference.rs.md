<!-- Procurement authority reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority reference contract for Procurement `integration`. The planned target `src/integration/authority_reference.rs` appears in the pinned master at source line 2016.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Procurement owns prepared sourcing/award evidence; Purchases owns authorized orders, Inventory stock, Budgeting reservations, Payables obligations, Accounting recognition, Ledger Services posting. A workflow result or message cannot substitute for authoritative outcomes. Keep authority reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence

# Integration

~~~text
versioned original owner facts and qualified approved sourcing outcomes
   ↓
Procurement authority reference contract
   ↓
separate domain receipts and qualified handoffs
~~~

# Scalability

No semantic limit is imposed on eligible authority reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OwnerEvidenceMissing`, `UnqualifiedAuthority`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OwnerRef`, `Scope`, `SourceRevision`, `ApprovalRef`, `ReceiptKind`, `OperationId`, `Amount`, `Currency`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approved award and scoped reservation are present but stock receipt absent. Do not treat inventory or a payable as recognized. Verify each downstream stage from its original owner. Check the archived authority reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
