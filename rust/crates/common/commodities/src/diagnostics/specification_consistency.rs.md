<!-- Specification consistency scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the specification consistency contract for Commodities `diagnostics`. The pinned owner design declares `src/diagnostics/specification_consistency.rs` at line 1094.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. For specification consistency, bound the diagnostics record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
frozen descriptor edition and scoped crosswalk
   ↓
Specification consistency scoped evidence
   ↓
read-only compatibility and migration review
~~~

# Scalability

No semantic limit is imposed on eligible specification consistency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two synthetic specifications use same lot ID but explicitly different units and grade editions. Distinguish convertible quantity comparison from incompatible grade classification and return both scoped sources.
