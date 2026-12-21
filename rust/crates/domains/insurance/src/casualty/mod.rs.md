# Ownership

This file owns the casualty module surface contract for Insurance `casualty`. The planned target `src/casualty/mod.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 633.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. Expose only mapped local interfaces: `casualty_claim.rs`, `directors_officers.rs`, `employer_liability.rs`, `general_liability.rs`, `legal_expense.rs`, `product_liability.rs`, `professional_indemnity.rs`, `public_liability.rs`. Importing the module does not advance a business state.

The facade separates externally supplied product references, claims and independently verified payment observations, without determining rights or liability.

# Integration

```text
bound product edition and authorized event evidence
   ↓
casualty module surface
   ↓
product-specific adjudication
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible casualty module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic claim references product P with an owner determination absent; reading the facade shows the claim record and missing outcome, without any adjudication.

Apply [I04](../../INSURANCE-ACCEPTANCE-164.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
