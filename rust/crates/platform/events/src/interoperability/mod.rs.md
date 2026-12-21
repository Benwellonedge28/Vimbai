<!-- Src Interoperability composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src interoperability module surface and declared child composition, including `cloudevents/mod.rs`, `external/mod.rs`, `interchange_context.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2498.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `asyncapi/`, `cloudevents/`, `external/`, `interchange_context.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `cloudevents/mod.rs`, `external/mod.rs`, `interchange_context.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Src Interoperability composition boundary
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. Exercise the composition with the verified neighboring interfaces `cloudevents/mod.rs`, `external/mod.rs`, `interchange_context.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
