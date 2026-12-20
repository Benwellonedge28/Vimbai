<!-- Src Datasets module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named datasets module interfaces, including `consistency.rs`, `definition.rs`, `manifest.rs`, `partition.rs`, `publication.rs`, `segment.rs`, `snapshot.rs`, `supersession.rs`, `temporal.rs`, `version.rs`. The pinned owner design declares `src/datasets/mod.rs` at line 261.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Define dataset scope and stable IDs. Catalogue presence, schema validity and authorized content availability are separate. No dataset lifecycle record can change another owner's source facts. Expose the mapped local interfaces: `consistency.rs`, `definition.rs`, `manifest.rs`, `materialisation/`, `partition.rs`, `publication.rs`, `segment.rs`, `snapshot.rs`, `supersession.rs`, `temporal.rs`, `version.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `consistency.rs`, `definition.rs`, `manifest.rs`, `partition.rs`, `publication.rs`, `segment.rs`, `snapshot.rs`, `supersession.rs`, `temporal.rs`, `version.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified data owner records and versioned catalogue metadata
   ↓
Src Datasets module boundary
   ↓
dataset lifecycle review and qualified reads
~~~

# Scalability

No semantic limit is imposed on eligible datasets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaConflict`, `SourceUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `schema_edition`, `scope_ref`, `source_revision`, `lineage_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two scopes use same dataset label; migration preserves independent stable IDs and rejects accidental cross-link. In a synthetic composition fixture, import each previously qualified child (`consistency.rs`, `definition.rs`, `manifest.rs`, `partition.rs`, `publication.rs`, `segment.rs`, `snapshot.rs`, `supersession.rs`, `temporal.rs`, `version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
