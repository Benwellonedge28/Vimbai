## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Consideration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consideration_definition.rs`, `consideration_validation.rs`, `contingent_consideration.rs`, `deferred_consideration.rs`, `mixed_consideration.rs`, `monetary_consideration.rs`, `no_consideration.rs`, `nonmonetary_consideration.rs`, `variable_consideration.rs`. The pinned owner design declares `src/consideration/mod.rs` at line 483.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `consideration_definition`, `consideration_validation`, `contingent_consideration`, `deferred_consideration`, `mixed_consideration`, `monetary_consideration`, `no_consideration`, `nonmonetary_consideration`, `variable_consideration`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `consideration_definition.rs`, `consideration_validation.rs`, `contingent_consideration.rs`, `deferred_consideration.rs`, `mixed_consideration.rs`, `monetary_consideration.rs`, `no_consideration.rs`, `nonmonetary_consideration.rs`, `variable_consideration.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified terms and actual exchange evidence
   ↓
Src Consideration interface composition
   ↓
Economic consideration facts
~~~

# Scalability

No semantic limit is imposed on valid consideration records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by component measure, applicable unit, original owner edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked exact Common arithmetic; stream effects and preserve uncovered or unresolved records.

# Errors

Use typed IncompatibleUnit / BasisMissing / PrecisionUnsupported / EffectUnqualified outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `leg_ref`, `amount_or_units`, `basis`, `condition_ref`, `state`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Measure and consideration provenance (NotRun). Observe delivery of six units conditional on separately accepted service. Record monetary leg USD12 and nonmonetary leg two declared units separately; no scalar total without owner valuation and compatible basis. Common legacy balance replay may turn invalid/missing amount into zero; preserve its own response but new validation distinguishes Missing, Invalid and exact zero. A well-formed measurement is not Ledger proof. For this module, compare closure over `consideration_definition.rs`, `consideration_validation.rs`, `contingent_consideration.rs`, `deferred_consideration.rs`, `mixed_consideration.rs`, `monetary_consideration.rs`, `no_consideration.rs`, `nonmonetary_consideration.rs`, `variable_consideration.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
