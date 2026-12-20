<!-- Src Interoperability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 902.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `canonical_schema`, `csv`, `export`, `external_mapping`, `import`, `json`, `reference_data_mapping`, `schema_version`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified external records and schema owners
   ↓
Src Interoperability interface composition
   ↓
Instrument import/export
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `schema_rev`, `profile`, `source_ref`, `mapping_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Qualified reference vs syntax and legacy (NotRun). A correctly shaped identifier with approved valid check digit but no qualifying registry assignment is structurally valid only. Replacing expected currency or class reference without changing visual values is unqualified. Import a legacy monthly loan as documented scope/terms; new nonmonthly profile requires actual qualified terms and does not alter old API behavior. For this module, compare closure over `canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
