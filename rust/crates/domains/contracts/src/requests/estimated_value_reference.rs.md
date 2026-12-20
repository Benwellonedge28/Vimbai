<!-- Contracts estimated value reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `requests::estimated_value_reference` Contracts boundary. Implement it at `src/requests/estimated_value_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Carry approximate amount and currency basis, keeping estimate out of actual commitment. Converting a request creates a draft, not an executed contract

# Integration

~~~text
authorized proposed need
   ↓
Contracts estimated value reference contract
   ↓
Contracts intake and drafting
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish InvalidRequest / RevisionConflict. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `request_id, scope, edition, origin_ref, disposition`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Convert one request twice and derive a draft from template v1. Template v2 does not rewrite that draft. Missing required field blocks submission, not retention of the draft. Exercise the archived estimated value reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
