## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EconomicEffect`: the money leg and the resource legs, kept apart. One figure for both is refused until the goods are valued (D141-B).

| Rule | Where it is tested |
| --- | --- |
| Money and goods stay separate legs | `money_and_goods_stay_separate_legs_and_a_missing_amount_is_not_zero` in `tests.rs` |

<!-- Economic_Events economic effect contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the economic effect contract in Economic Events `effects`. Planned Rust target: `src/effects/economic_effect.rs`. See pinned Economic Events design at source line 488. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Provide explicit independent effect classification and source. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified event and owner evidence
   ↓
Economic_Events economic effect contract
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

**Proposed; NotRun.** **Measure and consideration provenance (NotRun).** Observe delivery of six units conditional on separately accepted service. Record monetary leg USD12 and nonmonetary leg two declared units separately; no scalar total without owner valuation and compatible basis. Common legacy balance replay may turn invalid/missing amount into zero; preserve its own response but new validation distinguishes Missing, Invalid and exact zero. A well-formed measurement is not Ledger proof. Verify the economic effect result tracks its own scoped evidence; an unavailable owner result stays unresolved.
