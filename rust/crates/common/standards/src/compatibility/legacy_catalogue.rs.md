## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Legacy catalogue in standards; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy catalogue rule and qualification boundary within compatibility. The pinned owner design declares `src/compatibility/legacy_catalogue.rs` at line 935.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

Partial mappings are explicitly partial; acceptance evidence must be independently reviewed. A passed syntax check or mapping is not certification. For legacy catalogue, bound the compatibility record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults. A retired legacy catalogue record still resolves by recorded edition for replay but does not silently appear in a current-only catalogue view.

# Integration

~~~text
source editions and approved reference mappings
   ↓
Legacy catalogue in standards
   ↓
scoped conformance review
~~~

# Scalability

No semantic limit is imposed on eligible legacy catalogue work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingPartial`, `RequirementUnverified`, `ConformanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_edition`, `target_edition`, `mapping_kind`, `requirement_ref`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A retired legacy catalogue record still resolves by recorded edition for replay but does not silently appear in a current-only catalogue view.
