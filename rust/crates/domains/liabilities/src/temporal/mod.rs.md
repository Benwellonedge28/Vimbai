<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 768.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose the declared sibling contracts (`as_of_measurement`, `backdated_events`, `effective_dates`, `future_events`, `historical_reconstruction`, `recorded_dates`, `restatement`, `temporal_consistency`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep the previously verified interfaces `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Effective events and recorded outcomes
   ↓
Src Temporal composition boundary
   ↓
As-of liability reconstructors
~~~

# Scalability

No semantic limit is imposed on valid temporal records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites then recorded edition and scoped event ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page under a pinned snapshot with bounded buffers and check authorization on resumption; staged offline writes never imply commit.

# Errors

Use typed outcomes for DependencyMissing / AuthorityExpired / OwnerUnavailable / IncompleteCoverage. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `event_id`, `effective_at`, `recorded_at`, `reporting_cutoff`, `revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Offline and cutoff (NotRun). Capture a candidate settlement offline with cached policy and rate revision 4; owner withdraws authority before reconnect at revision 5. Do not mutate authoritative liability or mark payment verified; retain provisional state and rejection evidence. A second operation with a known prior commit but delayed notification resolves original ID without new effect. Preserve report view when a later correction is backdated. Exercise the composition with the verified neighboring interfaces `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
