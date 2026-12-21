<!-- Contracts confidentiality reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `negotiation::confidentiality_reference` Contracts boundary. Implement it at `src/negotiation/confidentiality_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Restrict readers and recipients per governing scope, including comparison exports. Preserve outstanding or conflicted scope when partial agreement is recorded

# Integration

~~~text
verified negotiation participants and proposal facts
   ↓
Contracts confidentiality reference contract
   ↓
Contracts review candidate
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish ConsentIncomplete / TermDisputed. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `session_id, participant_ref, term_edition, disposition`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A participant assents to one of two disputed terms. Record only that accepted edition. A stale review for the earlier draft cannot qualify the resolved draft. Exercise the archived confidentiality reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
