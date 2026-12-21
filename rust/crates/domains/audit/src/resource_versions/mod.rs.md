<!-- Src Resource Versions module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resource versions module interfaces, including `change_authority.rs`, `change_reason.rs`, `historical_reconstruction.rs`, `previous_version_reference.rs`, `resource_identity.rs`, `resource_snapshot.rs`, `resource_version.rs`, `state_digest_reference.rs`, `state_reference.rs`, `version_comparison.rs`, `version_history.rs`, `version_namespace.rs`, `version_sequence.rs`, `version_verification.rs`. The pinned owner design declares `src/resource_versions/mod.rs` at line 1506.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

History binds scoped subject identity, predecessor, sequence and owner receipt. Exact redelivery is idempotent. Timestamp, correlation tag or event checksum alone neither qualifies authorship nor proves history complete. Expose only the mapped child interfaces from this root: `change_authority.rs`, `change_reason.rs`, `historical_reconstruction.rs`, `previous_version_reference.rs`, `resource_identity.rs`, `resource_snapshot.rs`, `resource_version.rs`, `state_digest_reference.rs`, `state_reference.rs`, `version_comparison.rs`, `version_history.rs`, `version_namespace.rs`, `version_sequence.rs`, `version_verification.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `change_authority.rs`, `change_reason.rs`, `historical_reconstruction.rs`, `previous_version_reference.rs`, `resource_identity.rs`, `resource_snapshot.rs`, `resource_version.rs`, `state_digest_reference.rs`, `state_reference.rs`, `version_comparison.rs`, `version_history.rs`, `version_namespace.rs`, `version_sequence.rs`, `version_verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
durable source event owners
   ↓
Src Resource Versions module boundary
   ↓
authorized history and verifier
~~~

# Scalability

No semantic limit is imposed on eligible resource versions module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SequenceGap`, `ScopeMismatch`, `OutcomeUnknown`, `EventConflict`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `Scope`, `OriginalOperationId`, `EventId`, `Sequence`, `OwnerReceipt`, `SubjectRevision`, `PredecessorRef`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Read a fixed history of 501 events in pages and verify the final stored sequence independently. A replay of operation 501 returns its original event; with a known gap the report is incomplete. In a synthetic composition fixture, import each previously qualified child (`change_authority.rs`, `change_reason.rs`, `historical_reconstruction.rs`, `previous_version_reference.rs`, `resource_identity.rs`, `resource_snapshot.rs`, `resource_version.rs`, `state_digest_reference.rs`, `state_reference.rs`, `version_comparison.rs`, `version_history.rs`, `version_namespace.rs`, `version_sequence.rs`, `version_verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
