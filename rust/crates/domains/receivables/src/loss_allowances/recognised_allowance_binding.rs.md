<!-- Recognised Allowance Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the recognised allowance binding contract for Receivables `loss_allowances`. The pinned owner design declares `src/loss_allowances/recognised_allowance_binding.rs` at line 1281.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Carry recognised allowance binding with the exact named loss allowances record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Recognised Allowance Binding evidence boundary
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible recognised allowance binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once. At the recognised allowance binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry recognised allowance binding with the exact named loss allowances record, original scope and owner status. Compare the independent source result, not an inferred write.
