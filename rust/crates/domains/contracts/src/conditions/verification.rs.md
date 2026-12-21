<!-- Contracts verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `conditions::verification` Contracts boundary. Implement it at `src/conditions/verification.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind source evidence and approved assessment to reviewed revision and current criterion. Treat unavailable evidence as unresolved, not successful

# Integration

~~~text
qualified party and competent external evidence
   ↓
Contracts verification contract
   ↓
Contracts activation and exception owners
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish ConditionPending / WaiverInvalid. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `condition_id, required_revision, evidence_ref, effective_interval`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Approval for revision A plus signature evidence for revision B fails the B activation check. With the correctly approved signed B, an unresolved prerequisite still prevents becoming effective. A workflow reply marked completed is not execution proof. Exercise the archived verification invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
