<!-- Timesheet To Payroll; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `reconciliation::timesheet_to_payroll` contract within Projects: Compare approved time revisions and payroll intake identity; corrections do not rewrite prior approvals. The planned target `src/reconciliation/timesheet_to_payroll.rs` is declared in its pinned owner design, line 2706.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Compare approved time revisions and payroll intake identity; corrections do not rewrite prior approvals. For this family, equal totals cannot substitute for matched identities and authority receipts. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
independent authoritative records
   ↓
Timesheet To Payroll
   ↓
Projects reviewer and responsible remediation owner
~~~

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

**Proposed; NotRun.** Original suite case: An inventory movement and project acceptance have equal quantity but different lot ID. Keep an owned discrepancy and route a correction proposal; do not change either source, post or mark qualified reconciliation complete. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Compare approved time revisions and payroll intake identity; corrections do not rewrite prior approvals.
