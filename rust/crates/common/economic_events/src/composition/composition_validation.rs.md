## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events composition validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the composition validation contract in Economic Events `composition`. Planned Rust target: `src/composition/composition_validation.rs`. See pinned Economic Events design at source line 835. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Detect missing leg, contradictory scope or cycles; no partial implied completion. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified component facts
   ↓
Economic_Events composition validation contract
   ↓
Compound economic observations
~~~

# Scalability

No semantic limit is imposed on valid composition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by component measure, applicable unit, original owner edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked exact Common arithmetic; stream effects and preserve uncovered or unresolved records.

# Errors

Use typed IncompatibleUnit / BasisMissing / PrecisionUnsupported / EffectUnqualified outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `component_ref`, `group_ref`, `causal_order`, `allocation_basis`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Measure and consideration provenance (NotRun).** Observe delivery of six units conditional on separately accepted service. Record monetary leg USD12 and nonmonetary leg two declared units separately; no scalar total without owner valuation and compatible basis. Common legacy balance replay may turn invalid/missing amount into zero; preserve its own response but new validation distinguishes Missing, Invalid and exact zero. A well-formed measurement is not Ledger proof. Verify the composition validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
