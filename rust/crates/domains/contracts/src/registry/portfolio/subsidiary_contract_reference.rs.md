<!-- Contracts subsidiary contract reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `registry::portfolio::subsidiary_contract_reference` Contracts boundary. Implement it at `src/registry/portfolio/subsidiary_contract_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep legal instrument and organizational role independent of the parent’s rights. Avoid authority or identity decisions based on names or grouping

# Integration

~~~text
authorized registration and verified source references
   ↓
Contracts subsidiary contract reference contract
   ↓
Contracts register and portfolio view
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish IdentityCollision / RevisionConflict. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `registration_id, namespace, scoped_id, revision, occurrence_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Register scoped X with one source reference, then lose the reply after commit. Retry same operation returns the original registration; changed intent under same ID conflicts; same title in a separate Book is not a duplicate. Exercise the archived subsidiary contract reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
