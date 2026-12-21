# Ownership

This file owns the duplicate claim signal contract for Insurance `fraud_integration`. The planned target `src/fraud_integration/duplicate_claim_signal.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 965.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For duplicate claim signal, pin the fraud integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Store externally supplied duplicate-review references separately from unique claim identities; a signal never merges records or proves misconduct.

# Integration

```text
frozen approved model inputs and verified owner references
   ↓
duplicate claim signal
   ↓
actuarial review and Accounting
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible duplicate claim signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture claims C1 and C2 have an associated review signal S; both remain visible and neither adjudication is changed.

Apply [I06](../../INSURANCE-ACCEPTANCE-164.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
