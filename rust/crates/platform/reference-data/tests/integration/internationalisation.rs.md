<!-- Internationalisation evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the internationalisation verification fixture for Reference Data `tests/integration`. The pinned owner design declares `tests/integration/internationalisation.rs` at line 2302.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Use isolated synthetic internationalisation fixtures and verify exact scoped outcomes plus absence of unauthorized writes; skipped checks are NotRun.

# Integration

~~~text
sanitized dataset event and verified audience policy
   ↓
Internationalisation evidence boundary
   ↓
authorized observers and synthetic validation
~~~

# Scalability

No semantic limit is imposed on eligible internationalisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A private-source activation event reaches a public telemetry view only as a permitted redacted status. Omitted ownership evidence blocks acceptance. Proposed file-specific synthetic fixture: Two locale records share label but differ in code and interval; resolve exact input or report unsupported without changing default.
