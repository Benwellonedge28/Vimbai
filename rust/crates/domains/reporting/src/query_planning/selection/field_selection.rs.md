<!-- Reporting field selection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the field selection contract for Reporting `query_planning/selection`. The planned target `src/query_planning/selection/field_selection.rs` appears in the pinned master at source line 704.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Qualify authorized field selection at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data

# Integration

~~~text
qualified immutable datasets and authorized query
   ↓
Reporting field selection contract
   ↓
composed report candidate
~~~

# Scalability

No semantic limit is imposed on eligible field selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: With 501 matching authorized records a complete result shows 501 across pages. If one page fails, output is partial, not zero and not a verified report. Check the field selection boundary against the named owner proof.
