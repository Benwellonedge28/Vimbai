<!-- Contracts purchase order reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `relationships::purchase_order_reference` Contracts boundary. Implement it at `src/relationships/purchase_order_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Resolve Procurement order and status without treating local agreement as an issued order. Do not infer approval or rights from a relationship edge

# Integration

~~~text
verified scoped governing instruments
   ↓
Contracts purchase order reference contract
   ↓
Contracts dependency and precedence evaluation
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish UnresolvedReference / InvalidHierarchy. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `edge_id, source_id, target_id, revision, relation_kind`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Provide a party-role reference without current capacity, then add a subordinate agreement with missing parent edition or conflicting mandatory clause. Block qualification; no consent or precedence inferred. Exercise the archived purchase order reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
