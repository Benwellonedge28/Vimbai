<!-- Contracts lifecycle state contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `lifecycle::lifecycle_state` Contracts boundary. Implement it at `src/lifecycle/lifecycle_state.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Represent draft, approved, executed and effective independently of breach/dispute and archive status. Historical state and surviving obligations remain readable without mutating them

# Integration

~~~text
verified transition command and owner evidence
   ↓
Contracts lifecycle state contract
   ↓
Contracts lifecycle and historical view
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish TransitionRejected / OutcomeUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `contract_id, prior_revision, effective_at, transition_id, receipt_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Apply authorized amendment after an effective future date, then close the administrative record. Historical editions remain unchanged and named surviving obligations remain open. Check the archived lifecycle state invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
