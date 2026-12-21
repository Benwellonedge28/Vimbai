<!-- Procurement reconciliation verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped reconciliation verification administrative evidence boundary in verification; reconcile its original source and edition.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution or stock/financial effects.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Attach reconciliation verification to the exact named verification boundary, keeping claimed, accepted and independently verified status separate

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Procurement reconciliation verification contract
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results. Use the scoped reconciliation verification key as the resume lower bound and mark incomplete output

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** At the reconciliation verification boundary, exercise Rev176 F with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
