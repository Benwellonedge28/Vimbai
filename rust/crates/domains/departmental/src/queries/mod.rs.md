<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `allocation_driver_query.rs`, `ancestor_query.rs`, `budget_reference_query.rs`, `department_hierarchy.rs`, `department_lookup.rs`, `department_search.rs`, `departmental_financial_query.rs`, `descendant_query.rs`, `historical_snapshot.rs`, `internal_service_query.rs`, `management_history.rs`, `membership_history.rs`, `outstanding_operations.rs`, `pagination.rs`, `resource_assignment_query.rs`, `responsibility_centre_query.rs`, `restructuring_history.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2780.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`allocation_driver_query`, `ancestor_query`, `budget_reference_query`, `department_hierarchy`, `department_lookup`, `department_search`, `departmental_financial_query`, `descendant_query`, `historical_snapshot`, `internal_service_query`, `management_history`, `membership_history`, `outstanding_operations`, `pagination`, `resource_assignment_query`, `responsibility_centre_query`, `restructuring_history`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `allocation_driver_query.rs`, `ancestor_query.rs`, `budget_reference_query.rs`, `department_hierarchy.rs`, `department_lookup.rs`, `department_search.rs`, `departmental_financial_query.rs`, `descendant_query.rs`, `historical_snapshot.rs`, `internal_service_query.rs`, `management_history.rs`, `membership_history.rs`, `outstanding_operations.rs`, `pagination.rs`, `resource_assignment_query.rs`, `responsibility_centre_query.rs`, `restructuring_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized Departmental read requests
   ↓
Src Queries module boundary
   ↓
Scope-filtered snapshot clients
~~~

# Scalability

No semantic limit is imposed on valid queries records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned snapshot, declared sort key and immutable ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page or stream via bounded buffers; stop at a durable checkpoint and never expose ignored authorization changes.

# Errors

Use typed outcomes for CursorExpired / IncompleteCoverage / ScopeDenied / UnsupportedRevision. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `request_scope`, `snapshot_revision`, `filter`, `stable_cursor`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Causal delivery and qualified projections (NotRun). At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score. In a synthetic composition fixture, import each previously qualified child (`allocation_driver_query.rs`, `ancestor_query.rs`, `budget_reference_query.rs`, `department_hierarchy.rs`, `department_lookup.rs`, `department_search.rs`, `departmental_financial_query.rs`, `descendant_query.rs`, `historical_snapshot.rs`, `internal_service_query.rs`, `management_history.rs`, `membership_history.rs`, `outstanding_operations.rs`, `pagination.rs`, `resource_assignment_query.rs`, `responsibility_centre_query.rs`, `restructuring_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
