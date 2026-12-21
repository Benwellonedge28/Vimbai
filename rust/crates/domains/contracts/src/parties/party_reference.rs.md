<!-- Contracts party reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `parties::party_reference` Contracts boundary. Implement it at `src/parties/party_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Use verified party identity, organization scope and legal capacity; never use display names as keys. Identity, capacity and authority are independently qualified

# Integration

~~~text
verified Identity and representation evidence
   ↓
Contracts party reference contract
   ↓
Contracts party/consent validator
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish PartyUnverified / ConsentRequired. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `party_id, scope, effective_interval, capacity_ref, authority_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Provide a party-role reference without current capacity, then add a subordinate agreement with missing parent edition or conflicting mandatory clause. Block qualification; no consent or precedence inferred. Check the archived party reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
