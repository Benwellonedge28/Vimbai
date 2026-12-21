<!-- Reporting calculation mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation mapping contract for Reporting `query_planning/planning`. The planned target `src/query_planning/planning/calculation_mapping.rs` appears in the pinned master at source line 722.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external dispatch, physical control, or financial effect.

# Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Preserve the original calculation mapping source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history.

# Integration

~~~text
qualified immutable datasets and authorized query
   ↓
Reporting calculation mapping contract
   ↓
composed report candidate
~~~

# Scalability

No semantic limit is imposed on eligible calculation mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report. Verify the calculation mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
