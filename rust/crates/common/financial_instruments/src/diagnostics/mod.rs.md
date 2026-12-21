<!-- Src Diagnostics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_status.rs`, `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs`. The pinned owner design declares `src/diagnostics/mod.rs` at line 936.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `compatibility_status`, `coverage_report`, `diagnostic`, `integrity_status`, `registry_health`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `compatibility_status.rs`, `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified registry and validation observations
   ↓
Src Diagnostics interface composition
   ↓
Instrument readiness diagnostics
~~~

# Scalability

No semantic limit is imposed on valid diagnostics records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by pinned source edition and deterministic fixture sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated bounded datasets and record correctness before any timing claims.

# Errors

Use typed FixtureInvalid / MappingMismatch / CoverageMissing / NotRun outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `diagnostic_ref`, `scope`, `snapshot`, `kind`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Validation and reproducible benchmarking (NotRun). Freeze approved fixture versions and compare indexed queries and historical scopes with reference outcome before measuring. Exercise overflow, variant incompatibility, ambiguous lookup and unknown maturity without substituting values. Run concurrent readers across approved edition switch; no reader mixes source vintages. For this module, compare closure over `compatibility_status.rs`, `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
