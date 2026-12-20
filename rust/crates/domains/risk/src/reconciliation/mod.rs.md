<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `assessment_reconciliation.rs`, `control_reference_reconciliation.rs`, `discrepancy_resolution.rs`, `exposure_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `risk_register_reconciliation.rs`, `source_reference_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 1043.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. Expose the mapped local interfaces: `assessment_reconciliation.rs`, `control_reference_reconciliation.rs`, `discrepancy_resolution.rs`, `exposure_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `risk_register_reconciliation.rs`, `source_reference_reconciliation.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `assessment_reconciliation.rs`, `control_reference_reconciliation.rs`, `discrepancy_resolution.rs`, `exposure_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `risk_register_reconciliation.rs`, `source_reference_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed risk classification and scoped evidence
   ↓
Src Reconciliation module boundary
   ↓
authorized read and reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnqualified`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved risk report is revoked for a recipient before handoff; no title or payload leaks, and approval remains historically recorded. In a synthetic composition fixture, import each previously qualified child (`assessment_reconciliation.rs`, `control_reference_reconciliation.rs`, `discrepancy_resolution.rs`, `exposure_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `risk_register_reconciliation.rs`, `source_reference_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
