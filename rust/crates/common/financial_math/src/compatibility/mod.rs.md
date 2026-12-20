<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `legacy_discounting.rs`, `legacy_fx.rs`, `legacy_irr.rs`, `legacy_npv.rs`, `legacy_payback.rs`, `legacy_rate_conversion.rs`, `legacy_result_mapping.rs`, `legacy_rounding.rs`, `legacy_time_value.rs`, `migration_report.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 938.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `legacy_discounting`, `legacy_fx`, `legacy_irr`, `legacy_npv`, `legacy_payback`, `legacy_rate_conversion`, `legacy_result_mapping`, `legacy_rounding`, `legacy_time_value`, `migration_report`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `legacy_discounting.rs`, `legacy_fx.rs`, `legacy_irr.rs`, `legacy_npv.rs`, `legacy_payback.rs`, `legacy_rate_conversion.rs`, `legacy_result_mapping.rs`, `legacy_rounding.rs`, `legacy_time_value.rs`, `migration_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Existing Common and domain numerical APIs
   ↓
Src Compatibility interface composition
   ↓
Regression and migration boundaries
~~~

# Scalability

No semantic limit is imposed on valid compatibility records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned original schema, method/version and stable case sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Isolate fixture and migration execution and preserve old wire format in compatibility only.

# Errors

Use typed UnsupportedSchema / PrecisionLoss / QualificationMissing / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `legacy_ref`, `wire_version`, `qualified_basis`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Legacy compatibility and independently measured performance (NotRun). Retain Treasury's existing monthly conventional basis and decimal/API behaviors. Qualified generalized schedules require stated frequency and source coverage rather than monthly default. Verify exact serialization and typed undefined versus zero, and compare deterministic concurrent and streamed results with isolated reference fixtures before measuring execution costs. An unrun scenario receives NotRun. For this module, compare closure over `legacy_discounting.rs`, `legacy_fx.rs`, `legacy_irr.rs`, `legacy_npv.rs`, `legacy_payback.rs`, `legacy_rate_conversion.rs`, `legacy_result_mapping.rs`, `legacy_rounding.rs`, `legacy_time_value.rs`, `migration_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
