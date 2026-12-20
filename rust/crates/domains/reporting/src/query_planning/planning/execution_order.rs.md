<!-- Reporting execution order contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution order contract for Reporting `query_planning/planning`. The planned target `src/query_planning/planning/execution_order.rs` appears in the pinned master at source line 724.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Carry execution order with the exact qualified query planning / planning record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified immutable datasets and authorized query
   ↓
Reporting execution order contract
   ↓
composed report candidate
~~~

# Scalability

No semantic limit is imposed on eligible execution order work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report. Verify the execution order result tracks its own scoped evidence; an unavailable owner result stays unresolved.
