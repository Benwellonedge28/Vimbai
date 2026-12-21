# Ownership

This file owns the incident provider contract for Risk `ports`. The planned target `src/ports/incident_provider.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 1074.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. For incident provider, check current audience and full evidence edition. Keep simulated, incomplete, approved and verified distinct; each owning service confirms its own effect.

Keep observation identity and state without deriving resolved treatment from closed intake.

# Integration

```text
reviewed risk classification and scoped evidence
   ↓
incident provider
   ↓
authorized read and reporting consumers
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible incident provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A closed intake for incident I does not change treatment status while mitigating evidence is absent.

Apply [R05](../../RISK-ACCEPTANCE-171.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
