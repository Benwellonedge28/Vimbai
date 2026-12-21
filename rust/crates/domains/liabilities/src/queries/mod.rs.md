<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `counterparty_query.rs`, `filters.rs`, `historical_query.rs`, `liability_query.rs`, `movement_query.rs`, `obligation_query.rs`, `outstanding_query.rs`, `pagination.rs`, `portfolio_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 779.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`counterparty_query`, `filters`, `historical_query`, `liability_query`, `movement_query`, `obligation_query`, `outstanding_query`, `pagination`, `portfolio_query`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `counterparty_query.rs`, `filters.rs`, `historical_query.rs`, `liability_query.rs`, `movement_query.rs`, `obligation_query.rs`, `outstanding_query.rs`, `pagination.rs`, `portfolio_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized scoped client request
   ↓
Src Queries module boundary
   ↓
Liability read and report views
~~~

# Scalability

No semantic limit is imposed on valid queries records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites then recorded edition and scoped event ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page under a pinned snapshot with bounded buffers and check authorization on resumption; staged offline writes never imply commit.

# Errors

Use typed outcomes for DependencyMissing / AuthorityExpired / OwnerUnavailable / IncompleteCoverage. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `scope`, `filter`, `revision_cursor`, `coverage`, `result_refs`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Offline and cutoff (NotRun). Capture a candidate settlement offline with cached policy and rate revision 4; owner withdraws authority before reconnect at revision 5. Do not mutate authoritative liability or mark payment verified; retain provisional state and rejection evidence. A second operation with a known prior commit but delayed notification resolves original ID without new effect. Preserve report view when a later correction is backdated. In a synthetic composition fixture, import each previously qualified child (`counterparty_query.rs`, `filters.rs`, `historical_query.rs`, `liability_query.rs`, `movement_query.rs`, `obligation_query.rs`, `outstanding_query.rs`, `pagination.rs`, `portfolio_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
