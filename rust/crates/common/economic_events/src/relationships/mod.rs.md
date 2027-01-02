## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How events relate.

<!-- Src Relationships interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `causal_relationship.rs`, `correction_relationship.rs`, `correlation_relationship.rs`, `event_relationship.rs`, `exchange_relationship.rs`, `fulfilment_relationship.rs`, `preceding_event.rs`, `relationship_validation.rs`, `settlement_relationship.rs`, `subsequent_event.rs`, `supersession_relationship.rs`, `transformation_relationship.rs`. The pinned owner design declares `src/relationships/mod.rs` at line 820.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `causal_relationship`, `correction_relationship`, `correlation_relationship`, `event_relationship`, `exchange_relationship`, `fulfilment_relationship`, `preceding_event`, `relationship_validation`, `settlement_relationship`, `subsequent_event`, `supersession_relationship`, `transformation_relationship`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `causal_relationship.rs`, `correction_relationship.rs`, `correlation_relationship.rs`, `event_relationship.rs`, `exchange_relationship.rs`, `fulfilment_relationship.rs`, `preceding_event.rs`, `relationship_validation.rs`, `settlement_relationship.rs`, `subsequent_event.rs`, `supersession_relationship.rs`, `transformation_relationship.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized scoped event links
   ↓
Src Relationships interface composition
   ↓
Event relationship graph
~~~

# Scalability

No semantic limit is imposed on valid relationships records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `from_ref`, `to_ref`, `kind`, `edition`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Partial fulfillment, concurrency and historical correction (NotRun). Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. For this module, compare closure over `causal_relationship.rs`, `correction_relationship.rs`, `correlation_relationship.rs`, `event_relationship.rs`, `exchange_relationship.rs`, `fulfilment_relationship.rs`, `preceding_event.rs`, `relationship_validation.rs`, `settlement_relationship.rs`, `subsequent_event.rs`, `supersession_relationship.rs`, `transformation_relationship.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
