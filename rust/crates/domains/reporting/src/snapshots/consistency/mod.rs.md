<!-- Src Snapshots Consistency module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named consistency module interfaces, including `completeness_validation.rs`, `consistency_evidence.rs`, `currency_alignment.rs`, `source_version_alignment.rs`, `temporal_alignment.rs`. The pinned owner design declares `src/snapshots/consistency/mod.rs` at line 914.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Expose only declared child interfaces: `completeness_validation.rs`, `consistency_evidence.rs`, `currency_alignment.rs`, `source_version_alignment.rs`, `temporal_alignment.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `completeness_validation.rs`, `consistency_evidence.rs`, `currency_alignment.rs`, `source_version_alignment.rs`, `temporal_alignment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified immutable datasets and authorized query
   ↓
Src Snapshots Consistency module boundary
   ↓
composed report candidate
~~~

# Scalability

No semantic limit is imposed on eligible snapshots / consistency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report. In a synthetic composition fixture, import each previously qualified child (`completeness_validation.rs`, `consistency_evidence.rs`, `currency_alignment.rs`, `source_version_alignment.rs`, `temporal_alignment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
