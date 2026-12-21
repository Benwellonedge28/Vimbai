# Ownership

This file owns the allowance utilisation contract for Receivables `loss_allowances`. The planned target `src/loss_allowances/allowance_utilisation.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at pinned source line 1285.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Carry allowance utilisation with the exact named loss allowances record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Utilisation references an actual qualified write-off and cannot be inferred from provision.

# Integration

```text
qualified exposure evidence and approved accounting policies
   ↓
allowance utilisation
   ↓
approved impairment, assignment and recovery review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible allowance utilisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Start allowance USD20 and a pending USD5 write-off proposal; no utilisation until exact associated item is confirmed, and retry qualifies at most once.

Shared acceptance context: Apply [F](../../RECEIVABLES-ACCEPTANCE-158.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
