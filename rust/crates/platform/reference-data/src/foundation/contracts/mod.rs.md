<!-- Src Foundation Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation contracts module surface and declared child composition, including `dataset.rs`, `distribution.rs`, `persistence.rs`, `provider.rs`, `record.rs`, `resolution.rs`, `schema.rs`, `snapshot.rs`, `source.rs`, `validation.rs`. The pinned owner design declares `src/foundation/contracts/mod.rs` at line 476.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. Expose the mapped local interfaces: `dataset.rs`, `distribution.rs`, `persistence.rs`, `provider.rs`, `record.rs`, `resolution.rs`, `schema.rs`, `snapshot.rs`, `source.rs`, `validation.rs`. Importing the module performs no cache population, authoritative write or reference activation. Keep the previously verified interfaces `dataset.rs`, `distribution.rs`, `persistence.rs`, `provider.rs`, `record.rs`, `resolution.rs`, `schema.rs`, `snapshot.rs`, `source.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Src Foundation Contracts composition boundary
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible foundation / contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new unsupported currency string is not assumed to be a known two-decimal currency in a qualified operation. Exercise the composition with the verified neighboring interfaces `dataset.rs`, `distribution.rs`, `persistence.rs`, `provider.rs`, `record.rs`, `resolution.rs`, `schema.rs`, `snapshot.rs`, `source.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
