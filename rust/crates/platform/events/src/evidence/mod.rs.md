<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `acknowledgement_evidence.rs`, `checkpoint_verification.rs`, `commitment_evidence.rs`, `commitment_reference_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `envelope_verification.rs`, `event_evidence.rs`, `evidence_manifest.rs`, `federation_evidence.rs`, `producer_evidence.rs`, `provenance_verification.rs`, `publication_evidence.rs`, `replay_evidence.rs`, `routing_evidence.rs`, `scope_verification.rs`, `stream_verification.rs`, `subscription_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2354.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `acknowledgement_evidence.rs`, `checkpoint_verification.rs`, `commitment_evidence.rs`, `commitment_reference_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `envelope_verification.rs`, `event_evidence.rs`, `evidence_manifest.rs`, `federation_evidence.rs`, `producer_evidence.rs`, `producer_verification.rs`, `provenance_verification.rs`, `publication_evidence.rs`, `replay_evidence.rs`, `routing_evidence.rs`, `scope_verification.rs`, `stream_verification.rs`, `subscription_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `acknowledgement_evidence.rs`, `checkpoint_verification.rs`, `commitment_evidence.rs`, `commitment_reference_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `envelope_verification.rs`, `event_evidence.rs`, `evidence_manifest.rs`, `federation_evidence.rs`, `producer_evidence.rs`, `provenance_verification.rs`, `publication_evidence.rs`, `replay_evidence.rs`, `routing_evidence.rs`, `scope_verification.rs`, `stream_verification.rs`, `subscription_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Src Evidence module boundary
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. In a synthetic composition fixture, import each previously qualified child (`acknowledgement_evidence.rs`, `checkpoint_verification.rs`, `commitment_evidence.rs`, `commitment_reference_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `envelope_verification.rs`, `event_evidence.rs`, `evidence_manifest.rs`, `federation_evidence.rs`, `producer_evidence.rs`, `provenance_verification.rs`, `publication_evidence.rs`, `replay_evidence.rs`, `routing_evidence.rs`, `scope_verification.rs`, `stream_verification.rs`, `subscription_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
