## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Repeats, conflicts and corrections.

<!-- Src Corrections interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `classification_correction.rs`, `correction_definition.rs`, `correction_reason.rs`, `correction_validation.rs`, `duplicate_resolution.rs`, `event_retraction.rs`, `event_supersession.rs`, `factual_correction.rs`, `measurement_correction.rs`. The pinned owner design declares `src/corrections/mod.rs` at line 878.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `classification_correction`, `correction_definition`, `correction_reason`, `correction_validation`, `duplicate_resolution`, `event_retraction`, `event_supersession`, `factual_correction`, `measurement_correction`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `classification_correction.rs`, `correction_definition.rs`, `correction_reason.rs`, `correction_validation.rs`, `duplicate_resolution.rs`, `event_retraction.rs`, `event_supersession.rs`, `factual_correction.rs`, `measurement_correction.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized correction and durable source facts
   ↓
Src Corrections interface composition
   ↓
Immutable revision lineage
~~~

# Scalability

No semantic limit is imposed on valid corrections records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `original_ref`, `operation_id`, `new_revision`, `reason`, `qualified_fields`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Partial fulfillment, concurrency and historical correction (NotRun). Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. For this module, compare closure over `classification_correction.rs`, `correction_definition.rs`, `correction_reason.rs`, `correction_validation.rs`, `duplicate_resolution.rs`, `event_retraction.rs`, `event_supersession.rs`, `factual_correction.rs`, `measurement_correction.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
