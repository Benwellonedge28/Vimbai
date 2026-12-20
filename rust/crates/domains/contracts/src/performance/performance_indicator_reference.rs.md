<!-- Contracts performance indicator reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `performance::performance_indicator_reference` Contracts boundary. Implement it at `src/performance/performance_indicator_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind numerator, denominator, type and source, returning undefined for zero denominator. Keep delivery, acceptance, billing, settlement and posting distinct

# Integration

~~~text
authorized operations and acceptance evidence
   ↓
Contracts performance indicator reference contract
   ↓
Contracts qualification and Invoicing intent
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish EvidenceMissing / QuantityMismatch. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `delivery_id, criterion_edition, typed_quantity, disposition_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Ten units due, nine arrive, seven accepted. Leave three outstanding and pass at most seven accepted toward billing eligibility. Neither billing intent nor an invoice payment record is durable posting evidence. Exercise the archived performance indicator reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
