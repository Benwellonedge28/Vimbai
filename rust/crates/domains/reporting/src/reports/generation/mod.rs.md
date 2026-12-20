<!-- Src Reports Generation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named generation module interfaces, including `generation_context.rs`, `generation_plan.rs`, `generation_progress.rs`, `generation_receipt.rs`, `generation_request.rs`, `generation_result.rs`. The pinned owner design declares `src/reports/generation/mod.rs` at line 947.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Expose only declared child interfaces: `generation_context.rs`, `generation_execution.rs`, `generation_plan.rs`, `generation_progress.rs`, `generation_receipt.rs`, `generation_request.rs`, `generation_result.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `generation_context.rs`, `generation_plan.rs`, `generation_progress.rs`, `generation_receipt.rs`, `generation_request.rs`, `generation_result.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified immutable datasets and authorized query
   ↓
Src Reports Generation module boundary
   ↓
composed report candidate
~~~

# Scalability

No semantic limit is imposed on eligible reports / generation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report. In a synthetic composition fixture, import each previously qualified child (`generation_context.rs`, `generation_plan.rs`, `generation_progress.rs`, `generation_receipt.rs`, `generation_request.rs`, `generation_result.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
