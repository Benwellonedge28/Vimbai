<!-- Contracts exclusive right reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `rights::exclusive_right_reference` Contracts boundary. Implement it at `src/rights/exclusive_right_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep exclusivity scope and overlapping parties separately evidenced. Record exercise and disposition without authorizing unrelated rights or payouts

# Integration

~~~text
governing terms and qualified holder evidence
   ↓
Contracts exclusive right reference contract
   ↓
Contracts rights assessment
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish RightUnavailable / Unauthorized. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `right_id, holder_ref, effective_interval, condition_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A designated holder exercises a right after an unrelated waiver. Preserve the original right and reject mismatched actor or scope; neither an exercised right nor a waiver posts money. Exercise the archived exclusive right reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
