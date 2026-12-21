# Ownership

This file owns the coordination of benefits contract for Insurance `health`. The planned target `src/health/coordination_of_benefits.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 606.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. For coordination of benefits, pin the health record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Retain opaque provider-supplied coverage and allocation records independently, without deciding treatment or eligibility.

# Integration

```text
bound product edition and authorized event evidence
   ↓
coordination of benefits
   ↓
product-specific adjudication
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible coordination of benefits work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture has allocated observations A1 USD40 and A2 USD30, with one unconfirmed; totals separate USD40 confirmed and USD30 pending.

Apply [I04](../../INSURANCE-ACCEPTANCE-164.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
