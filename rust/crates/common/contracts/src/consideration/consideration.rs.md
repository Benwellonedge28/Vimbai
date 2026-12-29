## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`MonetaryConsideration`: an amount, a three-letter currency and its decimal places. A price is more than nothing and has no part smaller than its currency has.

| Rule | Where it is tested |
| --- | --- |
| A currency without cents is split in whole units and a finer price is refused | `a_currency_without_cents_is_split_in_whole_units_and_a_finer_price_is_refused` in `payment_terms/payment_schedule.rs` |

<!-- Consideration scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the consideration contract in Common Contracts `consideration`. The pinned owner design declares `src/consideration/consideration.rs` at line 551.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Keep hypothetical, contracted and verified received legs separate. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified owner amount/quantity facts
   ↓
Consideration scoped evidence
   ↓
Contract consideration descriptors
~~~

# Scalability

No semantic limit is imposed on valid consideration records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `leg_ref`, `scope`, `amount_or_units`, `basis`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** A fixture agreement states 2 hours and 20 USD in different typed legs. Preserve both and leave combined valuation unqualified absent a supplied basis, not a joined quantity of 22.
