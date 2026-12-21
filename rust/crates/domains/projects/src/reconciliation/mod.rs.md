# Ownership

This file owns the proposed `reconciliation::mod` contract within Projects: Expose comparison and remediation proposal interfaces without rewriting source systems.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2698; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose comparison and remediation proposal interfaces without rewriting source systems. For this family, equal totals cannot substitute for matched identities and authority receipts. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Reconciliation evidence identifies missing member records and provenance rather than relying on count alone. Exact direct child contracts: `discrepancy.rs`, `milestone_to_acceptance.rs`, `portfolio_reconciliation.rs`, `programme_reconciliation.rs`, `progress_to_evidence.rs`, `project_to_assets.rs`, `project_to_budget.rs`, `project_to_contract.rs`, `project_to_costing_job.rs`, `project_to_financial_outcome.rs`, `project_to_inventory.rs`, `project_to_invoice.rs`, `project_to_procurement.rs`, `project_to_recognition.rs`, `reconciliation_case.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `timesheet_to_payroll.rs`.

# Integration

```text
independent authoritative records
   ↓
reconciliation::mod
   ↓
Projects reviewer and responsible remediation owner
```

Proposed input: `ComparisonRequest`; result: `ReconciliationStatus`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including ReferenceMismatch / IncomparableCut. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: left_cut, right_cut, stable_ids, discrepancy_ref. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Two lists with same count have different project identifiers; report mismatched IDs.

Acceptance [M11](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m11) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
