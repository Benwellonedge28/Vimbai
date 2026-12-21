# Ownership

This file owns the limit breached contract for Risk `events`. The planned target `src/events/limit_breached.rs` appears in the [pinned master](../../RISK-DESIGN.md) at pinned source line 983.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. For limit breached, bind the events record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

An internal threshold event needs compatible exposure and limit snapshots plus explicit boundary convention. It does not execute financial restrictions.

# Integration

```text
reviewed risk classification and scoped evidence
   ↓
limit breached
   ↓
authorized read and reporting consumers
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible limit breached work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): With a strict-greater-than cap USD100, exposure equal at USD100 emits no breach. Exact USD100.000001 triggers one event; replay the same observation does not create additional breach or freeze actions.

Original acceptance context: Apply [R05](../../RISK-ACCEPTANCE-171.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
