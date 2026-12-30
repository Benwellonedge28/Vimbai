## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What an event changed.

<!-- Src Effects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `condition_effect.rs`, `contingent_effect.rs`, `control_effect.rs`, `custody_effect.rs`, `economic_effect.rs`, `effect_validation.rs`, `informational_effect.rs`, `location_effect.rs`, `monetary_effect.rs`, `obligation_effect.rs`, `ownership_effect.rs`, `quantity_effect.rs`, `resource_effect.rs`, `rights_effect.rs`, `value_effect.rs`. The pinned owner design declares `src/effects/mod.rs` at line 495.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `condition_effect`, `contingent_effect`, `control_effect`, `custody_effect`, `economic_effect`, `effect_validation`, `informational_effect`, `location_effect`, `monetary_effect`, `obligation_effect`, `ownership_effect`, `quantity_effect`, `resource_effect`, `rights_effect`, `value_effect`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `condition_effect.rs`, `contingent_effect.rs`, `control_effect.rs`, `custody_effect.rs`, `economic_effect.rs`, `effect_validation.rs`, `informational_effect.rs`, `location_effect.rs`, `monetary_effect.rs`, `obligation_effect.rs`, `ownership_effect.rs`, `quantity_effect.rs`, `resource_effect.rs`, `rights_effect.rs`, `value_effect.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified event and owner evidence
   ↓
Src Effects interface composition
   ↓
Event effect descriptors
~~~

# Scalability

No semantic limit is imposed on valid effects records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by component measure, applicable unit, original owner edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked exact Common arithmetic; stream effects and preserve uncovered or unresolved records.

# Errors

Use typed IncompatibleUnit / BasisMissing / PrecisionUnsupported / EffectUnqualified outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_ref`, `kind`, `subject_ref`, `quantity`, `value`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Measure and consideration provenance (NotRun). Observe delivery of six units conditional on separately accepted service. Record monetary leg USD12 and nonmonetary leg two declared units separately; no scalar total without owner valuation and compatible basis. Common legacy balance replay may turn invalid/missing amount into zero; preserve its own response but new validation distinguishes Missing, Invalid and exact zero. A well-formed measurement is not Ledger proof. For this module, compare closure over `condition_effect.rs`, `contingent_effect.rs`, `control_effect.rs`, `custody_effect.rs`, `economic_effect.rs`, `effect_validation.rs`, `informational_effect.rs`, `location_effect.rs`, `monetary_effect.rs`, `obligation_effect.rs`, `ownership_effect.rs`, `quantity_effect.rs`, `resource_effect.rs`, `rights_effect.rs`, `value_effect.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
