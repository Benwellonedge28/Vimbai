<!-- Impairment / credit impaired evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit impaired evidence contract for Receivables `impairment/assessment`. The planned target `src/impairment/assessment/credit_impaired_evidence.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1183.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Credit impaired evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Impairment / credit impaired evidence
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible credit impaired evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Credit impaired evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
