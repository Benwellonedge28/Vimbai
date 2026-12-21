<!-- Src Integration Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `departmental_snapshot.rs`, `reporting_dimension.rs`. The pinned owner design declares `src/integration/reporting/mod.rs` at line 2624.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`departmental_snapshot`, `reporting_dimension`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `departmental_snapshot.rs`, `reporting_dimension.rs`. Importing the group dispatches no work.

# Integration

~~~text
Departmental snapshots and Reporting owner
   ↓
Src Integration Reporting module boundary
   ↓
Authorized report assembly
~~~

# Scalability

No semantic limit is imposed on valid integration/reporting records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `snapshot_ref`, `dimension_ref`, `cutoff`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Owner boundaries (NotRun). For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify. In a synthetic composition fixture, import each previously qualified child (`departmental_snapshot.rs`, `reporting_dimension.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
