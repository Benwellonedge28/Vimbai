<!-- Contracts jurisdiction reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `context::jurisdiction_reference` Contracts boundary. Implement it at `src/context/jurisdiction_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep competent authority determination and effective interval; do not infer from address or locale. Scope and authority are resolved before any protected data lookup

# Integration

~~~text
Books, Identity and governing authority
   ↓
Contracts jurisdiction reference contract
   ↓
Contracts scoped handler
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish ScopeMismatch / AuthorityUnavailable. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `actor_ref, book_id, tenant_id, effective_at, reviewed_revision`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Use a valid actor but authorization for another Book or expired policy. No record metadata, approval or durable effect is exposed. A later authorized retry remains linked to its original binding. Exercise the archived jurisdiction reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
