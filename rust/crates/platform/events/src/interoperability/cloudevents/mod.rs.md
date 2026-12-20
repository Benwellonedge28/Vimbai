<!-- Src Interoperability Cloudevents module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named cloudevents module interfaces, including `binary_format.rs`, `conformance_validation.rs`, `envelope_mapping.rs`, `extension_mapping.rs`, `structured_format.rs`. The pinned owner design declares `src/interoperability/cloudevents/mod.rs` at line 2502.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `binary_format.rs`, `conformance_validation.rs`, `envelope_mapping.rs`, `extension_mapping.rs`, `structured_format.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `binary_format.rs`, `conformance_validation.rs`, `envelope_mapping.rs`, `extension_mapping.rs`, `structured_format.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Src Interoperability Cloudevents module boundary
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / cloudevents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. In a synthetic composition fixture, import each previously qualified child (`binary_format.rs`, `conformance_validation.rs`, `envelope_mapping.rs`, `extension_mapping.rs`, `structured_format.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
