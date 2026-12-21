# Ownership

This file owns the exposure changed contract for Risk `events`. The planned target `src/events/exposure_changed.rs` appears in the [pinned master](../../RISK-DESIGN.md) at pinned source line 982.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. For exposure changed, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

An exposure-change event names previous/current owner snapshot identities and exact comparability basis. A revision-only change can be recorded without claiming amount changed.

# Integration

```text
reviewed risk classification and scoped evidence
   ↓
exposure changed
   ↓
authorized read and reporting consumers
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible exposure changed work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Change exposure from USD20 to USD23 under matching basis and report USD3 delta. Supply R2 USD23 following R1 USD23 while value unchanged and demand provenance-change status rather than nonzero movement.

Original acceptance context: Apply [R05](../../RISK-ACCEPTANCE-171.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
