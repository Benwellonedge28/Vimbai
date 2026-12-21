<!-- Impairment / portfolio segmentation; planned design only, no implementation claimed. -->

# Ownership

This file owns the portfolio segmentation contract for Receivables `impairment/assessment`. The planned target `src/impairment/assessment/portfolio_segmentation.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1180.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Carry portfolio segmentation with the exact named impairment / assessment record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Impairment / portfolio segmentation
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible portfolio segmentation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry portfolio segmentation with the exact named impairment / assessment record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
