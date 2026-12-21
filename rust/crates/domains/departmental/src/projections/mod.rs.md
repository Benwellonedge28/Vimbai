<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `department_directory.rs`, `departmental_budget_overview.rs`, `departmental_financial_overview.rs`, `internal_service_overview.rs`, `management_overview.rs`, `organisation_chart.rs`, `performance_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `resource_overview.rs`, `responsibility_centre_overview.rs`, `restructuring_overview.rs`, `workforce_overview.rs`. The pinned owner design declares `src/projections/mod.rs` at line 2808.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`department_directory`, `departmental_budget_overview`, `departmental_financial_overview`, `internal_service_overview`, `management_overview`, `organisation_chart`, `performance_overview`, `projection_freshness`, `projection_watermark`, `rebuild`, `resource_overview`, `responsibility_centre_overview`, `restructuring_overview`, `workforce_overview`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `department_directory.rs`, `departmental_budget_overview.rs`, `departmental_financial_overview.rs`, `internal_service_overview.rs`, `management_overview.rs`, `organisation_chart.rs`, `performance_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `resource_overview.rs`, `responsibility_centre_overview.rs`, `restructuring_overview.rs`, `workforce_overview.rs`. Importing the group dispatches no work.

# Integration

~~~text
Committed input and owner outcome streams
   ↓
Src Projections module boundary
   ↓
Departmental read models
~~~

# Scalability

No semantic limit is imposed on valid projections records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned snapshot, declared sort key and immutable ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page or stream via bounded buffers; stop at a durable checkpoint and never expose ignored authorization changes.

# Errors

Use typed outcomes for CursorExpired / IncompleteCoverage / ScopeDenied / UnsupportedRevision. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `projection_id`, `snapshot_revision`, `source_watermark`, `coverage`, `source_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Causal delivery and qualified projections (NotRun). At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score. In a synthetic composition fixture, import each previously qualified child (`department_directory.rs`, `departmental_budget_overview.rs`, `departmental_financial_overview.rs`, `internal_service_overview.rs`, `management_overview.rs`, `organisation_chart.rs`, `performance_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `resource_overview.rs`, `responsibility_centre_overview.rs`, `restructuring_overview.rs`, `workforce_overview.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
