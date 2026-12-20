<!-- Src Views Freshness module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named freshness module interfaces, including `calculation_version.rs`, `consistency_status.rs`, `projection_status.rs`, `source_version.rs`, `stale_input.rs`. The pinned owner design declares `src/views/freshness/mod.rs` at line 1766.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A placeholder, estimate, measured zero and missing result have distinct tags. No result event authorizes an effect or expands disclosure rights. Expose only the mapped local interfaces: `calculation_version.rs`, `consistency_status.rs`, `projection_status.rs`, `source_version.rs`, `stale_input.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `calculation_version.rs`, `consistency_status.rs`, `projection_status.rs`, `source_version.rs`, `stale_input.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized measurements, state change evidence and display rules
   ↓
Src Views Freshness module boundary
   ↓
scoped monitoring and authorized next-step review
~~~

# Scalability

No semantic limit is imposed on eligible views / freshness module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnqualified`, `DisclosureDenied`, `EditionSuperseded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observed_at`, `meaning_kind`, `basis_edition`, `access_ref`, `original_event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view. In a synthetic composition fixture, import each previously qualified child (`calculation_version.rs`, `consistency_status.rs`, `projection_status.rs`, `source_version.rs`, `stale_input.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
