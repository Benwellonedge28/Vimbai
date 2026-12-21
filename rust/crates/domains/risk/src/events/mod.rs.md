# Ownership

This file owns the events module surface contract for Risk `events`. The planned target `src/events/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 976.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. Expose the mapped local interfaces: `control_failed.rs`, `exposure_changed.rs`, `limit_breached.rs`, `risk_assessed.rs`, `risk_changed.rs`, `risk_closed.rs`, `risk_event.rs`, `risk_identified.rs`, `risk_materialized.rs`, `treatment_changed.rs`. Importing the module commits nothing and changes no authority.

Risk event facade preserves source event ID and explicit observation status independent of confirmed financial effect.

# Integration

```text
reviewed risk classification and scoped evidence
   ↓
events module surface
   ↓
authorized read and reporting consumers
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two observed exposure-change records with different IDs remain distinct; duplicated ID is not counted twice, no posting result inferred.

Apply [R05](../../RISK-ACCEPTANCE-171.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
