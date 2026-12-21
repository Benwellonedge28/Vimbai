# Ownership

This file owns the temporal module surface contract for Risk `temporal`. The planned target `src/temporal/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 998.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. Expose the mapped local interfaces: `assessment_time.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `observation_time.rs`, `recorded_time.rs`, `retrospective_correction.rs`, `risk_as_of.rs`. Importing the module commits nothing and changes no authority.

Temporal facade distinguishes recorded, effective and observed timestamps; corrections preserve prior editions.

# Integration

```text
reviewed risk classification and scoped evidence
   ↓
temporal module surface
   ↓
authorized read and reporting consumers
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A correction recorded in June has April effective date, preserving original May record and separate June correction provenance.

Apply [R05](../../RISK-ACCEPTANCE-171.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
