# Ownership

This file owns the claims experience input contract for Insurance `actuarial_integration`. The planned target `src/actuarial_integration/claims_experience_input.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 892.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For claims experience input, pin the actuarial integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Experience input retains the scoped claims observation IDs and reporting cutoff, excluding records outside the stated cohort.

# Integration

```text
frozen approved model inputs and verified owner references
   ↓
claims experience input
   ↓
actuarial review and Accounting
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible claims experience input work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture has two claims in book A and one in book B; the A input contains two distinct records, not three.

Apply [I06](../../INSURANCE-ACCEPTANCE-164.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
