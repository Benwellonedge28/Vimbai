<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `causation.rs`, `consumer_identity.rs`, `correlation.rs`, `delivery_identity.rs`, `event_identity.rs`, `identifiers.rs`, `invariants.rs`, `partition_identity.rs`, `provenance.rs`, `scope.rs`, `stream_identity.rs`, `time.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 402.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Expose only declared child interfaces: `causation.rs`, `consumer_identity.rs`, `correlation.rs`, `delivery_identity.rs`, `event_identity.rs`, `identifiers.rs`, `invariants.rs`, `partition_identity.rs`, `producer_identity.rs`, `provenance.rs`, `scope.rs`, `stream_identity.rs`, `subscription_identity.rs`, `time.rs`, `version.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `causation.rs`, `consumer_identity.rs`, `correlation.rs`, `delivery_identity.rs`, `event_identity.rs`, `identifiers.rs`, `invariants.rs`, `partition_identity.rs`, `provenance.rs`, `scope.rs`, `stream_identity.rs`, `time.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved producer and registered schema edition
   ↓
Src Foundation composition boundary
   ↓
qualified event intake
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same event is submitted twice with identical scoped identity/payload; one durable record. Replacing the payload under the same ID returns conflict; scope disagreement blocks admission without a broadcast. Exercise the composition with the verified neighboring interfaces `causation.rs`, `consumer_identity.rs`, `correlation.rs`, `delivery_identity.rs`, `event_identity.rs`, `identifiers.rs`, `invariants.rs`, `partition_identity.rs`, `provenance.rs`, `scope.rs`, `stream_identity.rs`, `time.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
