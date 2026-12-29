## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`schedule`: each instalment's day, counted from the first with the Calendar crate, and its amount, an equal share in the currency's places with what cannot be split given a smallest unit at a time to the first instalments. The parts add back to the price exactly.

| Rule | Where it is tested |
| --- | --- |
| A hundred dollars in three parts adds back to a hundred | `a_hundred_dollars_in_three_parts_adds_back_to_a_hundred_and_the_days_count_from_the_first` in `payment_terms/payment_schedule.rs` |

<!-- Contracts payment schedule contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the payment schedule contract in Common Contracts `payment_terms`. Planned Rust target: `src/payment_terms/payment_schedule.rs`. See pinned Common Contracts design at source line 581. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve qualified timing and exact component purposes. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved financial terms and qualified receipts
   ↓
Contracts payment schedule contract
   ↓
Payment obligation descriptions
~~~

# Scalability

No semantic limit is imposed on valid payment terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `component`, `amount_currency`, `date_basis`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial performance and financial authority (NotRun).** Qualified service contract calls for ten units at USD2.50. Document seven performed, beneficiary independently accepts six. Record four not yet accepted, including one delivered pending review; eligible proposed amount is USD15.00. Positive approval, draft invoice or payment notification cannot prove applied settlement or Ledger commitment. Accounting independently recognizes any effect. Verify the payment schedule result tracks its own scoped evidence; an unavailable owner result stays unresolved.
