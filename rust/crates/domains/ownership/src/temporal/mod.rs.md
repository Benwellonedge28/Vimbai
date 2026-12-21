<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `as_of_ownership.rs`, `backdated_events.rs`, `effective_time.rs`, `future_effective_events.rs`, `historical_reconstruction.rs`, `record_date_snapshot.rs`, `recorded_time.rs`, `temporal_consistency.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 721.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `as_of_ownership`, `backdated_events`, `effective_time`, `future_effective_events`, `historical_reconstruction`, `record_date_snapshot`, `recorded_time`, `temporal_consistency`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Keep the previously verified interfaces `as_of_ownership.rs`, `backdated_events.rs`, `effective_time.rs`, `future_effective_events.rs`, `historical_reconstruction.rs`, `record_date_snapshot.rs`, `recorded_time.rs`, `temporal_consistency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Effective and recorded ownership history
   ↓
Src Temporal composition boundary
   ↓
Historical rights reads
~~~

# Scalability

No semantic limit is imposed on eligible temporal records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by causal prerequisites then original owner sequence and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues and preserve durable checkpoints. Never hold a write lock through owner I/O or fall back to a new ID.

# Errors

Use typed OwnerUnavailable / AuthorityExpired / ChangedIntent / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `event_id`, `effective_at`, `recorded_at`, `record_cutoff`, `revision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Temporal and offline replay (NotRun). On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff. Exercise the composition with the verified neighboring interfaces `as_of_ownership.rs`, `backdated_events.rs`, `effective_time.rs`, `future_effective_events.rs`, `historical_reconstruction.rs`, `record_date_snapshot.rs`, `recorded_time.rs`, `temporal_consistency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
