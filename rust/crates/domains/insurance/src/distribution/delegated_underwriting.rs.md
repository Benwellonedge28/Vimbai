# Ownership

This file owns the delegated underwriting contract for Insurance `distribution`. The planned target `src/distribution/delegated_underwriting.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 845.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. For delegated underwriting, pin the distribution record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Delegation is represented by its owner-issued record and effective edition; merely importing it does not create approval.

# Integration

```text
approved quote and bound policy terms
   ↓
delegated underwriting
   ↓
coverage adjudicator and Accounting intake
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible delegated underwriting work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyNotBound`, `TermsConflict`, `UnknownLimit`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture contains a delegation record D1 and a pending proposal R; the proposal remains pending without an owner decision.

Apply [I02](../../INSURANCE-ACCEPTANCE-164.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
