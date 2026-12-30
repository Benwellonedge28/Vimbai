## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`MonetaryAmount`: known, missing or invalid. Nothing written is missing, words that are not a number are invalid, and only "0" is zero (D141-B).

| Rule | Where it is tested |
| --- | --- |
| A missing amount is not zero | `money_and_goods_stay_separate_legs_and_a_missing_amount_is_not_zero` in `tests.rs` |

<!-- Economic_Events monetary measurement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the monetary measurement contract in Economic Events `measurements`. Planned Rust target: `src/measurements/monetary_measurement.rs`. See pinned Economic Events design at source line 463. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use Common exact Money and explicit currency; no automatic conversion. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Exact Common values and endorsed evidence
   ↓
Economic_Events monetary measurement contract
   ↓
Economic Event measurements
~~~

# Scalability

No semantic limit is imposed on valid measurements records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by component measure, applicable unit, original owner edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked exact Common arithmetic; stream effects and preserve uncovered or unresolved records.

# Errors

Use typed IncompatibleUnit / BasisMissing / PrecisionUnsupported / EffectUnqualified outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `measure_ref`, `kind`, `unit`, `value`, `basis`, `as_of`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Measure and consideration provenance (NotRun).** Observe delivery of six units conditional on separately accepted service. Record monetary leg USD12 and nonmonetary leg two declared units separately; no scalar total without owner valuation and compatible basis. Common legacy balance replay may turn invalid/missing amount into zero; preserve its own response but new validation distinguishes Missing, Invalid and exact zero. A well-formed measurement is not Ledger proof. Verify the monetary measurement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
