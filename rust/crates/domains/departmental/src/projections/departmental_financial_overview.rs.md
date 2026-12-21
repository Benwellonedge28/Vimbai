<!-- Departmental Financial Overview; planned design only, no implementation claimed. -->

# Ownership

This file owns the departmental financial overview contract in Departmental `projections`. The pinned owner design declares `src/projections/departmental_financial_overview.rs` at line 2817.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Use recognized as-of Accounting and Ledger receipts for qualified states; label legacy projections. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Committed input and owner outcome streams
   ↓
Departmental Financial Overview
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

**Proposed; NotRun.** Causal delivery and qualified projections (NotRun). At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score. In the departmental financial overview projection verify: Use recognized as-of Accounting and Ledger receipts for qualified states; label legacy projections. No owner state changes when inspecting the result.
