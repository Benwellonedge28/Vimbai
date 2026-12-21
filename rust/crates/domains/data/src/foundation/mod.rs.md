<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `capabilities.rs`, `configuration.rs`, `context.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `limits.rs`, `types.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 216.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Define dataset scope and stable IDs. Catalogue presence, schema validity and authorized content availability are separate. No dataset lifecycle record can change another owner's source facts. Expose the mapped local interfaces: `capabilities.rs`, `configuration.rs`, `context.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `limits.rs`, `types.rs`, `version.rs`. Loading a module does not activate permissions or change durable state. Keep the previously verified interfaces `capabilities.rs`, `configuration.rs`, `context.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `limits.rs`, `types.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified data owner records and versioned catalogue metadata
   ↓
Src Foundation composition boundary
   ↓
dataset lifecycle review and qualified reads
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaConflict`, `SourceUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `schema_edition`, `scope_ref`, `source_revision`, `lineage_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two scopes use same dataset label; migration preserves independent stable IDs and rejects accidental cross-link. Exercise the composition with the verified neighboring interfaces `capabilities.rs`, `configuration.rs`, `context.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `limits.rs`, `types.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
