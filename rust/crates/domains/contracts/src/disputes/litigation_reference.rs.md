<!-- Contracts litigation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `disputes::litigation_reference` Contracts boundary. Implement it at `src/disputes/litigation_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Link authorized case identity and status; do not interpret law or decide liability. Neither an allegation nor a qualified remedy decision substitutes for verified payment or posting

# Integration

~~~text
qualified assertions, competent review and owner receipts
   ↓
Contracts litigation reference contract
   ↓
Contracts dispute register and owners’ requests
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish ClaimUnresolved / SettlementUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `case_id, decision_ref, relief_scope, exact_currency, owner_outcome`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Agree USD30 on a USD100 claim, then receive an unrelated USD30 receipt. Keep USD30 settlement terms and unknown payment distinct and do not falsely close disputed residual scope. Exercise the archived litigation reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
