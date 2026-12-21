# Ownership

This file owns the allowance rollforward contract for Receivables `loss_allowances`. The planned target `src/loss_allowances/allowance_rollforward.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at pinned source line 1288.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Carry allowance rollforward with the exact named loss allowances record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Rollforward preserves separately qualified components and predecessor.

# Integration

```text
qualified exposure evidence and approved accounting policies
   ↓
allowance rollforward
   ↓
approved impairment, assignment and recovery review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible allowance rollforward work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Start USD20, add USD5 and release USD3; qualified close USD22, unchanged gross, and a recovery record must not implicitly fill a missing component.

Shared acceptance context: Apply [F](../../RECEIVABLES-ACCEPTANCE-158.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
