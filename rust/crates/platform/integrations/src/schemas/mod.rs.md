<!-- Schemas module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the schemas module surface contract for Integrations `schemas`. The pinned owner design declares `src/schemas/mod.rs` at line 966.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `evolution/`, `external_schema.rs`, `schema_descriptor.rs`, `schema_fingerprint.rs`, `schema_reference.rs`, `schema_registry.rs`, `schema_version.rs`, `validation/`. Importing does not call a provider, dispatch delivery or apply effects. Verify these unchanged named child design contracts: `external_schema.rs`, `schema_descriptor.rs`, `schema_fingerprint.rs`, `schema_reference.rs`, `schema_registry.rs`, `schema_version.rs`, `validation/mod.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Schemas module composition
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible schemas module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. Exercise `external_schema.rs`, `schema_descriptor.rs`, `schema_fingerprint.rs`, `schema_reference.rs`, `schema_registry.rs`, `schema_version.rs`, `validation/mod.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
