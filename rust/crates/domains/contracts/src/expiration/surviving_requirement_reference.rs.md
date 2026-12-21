<!-- Contracts surviving requirement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `expiration::surviving_requirement_reference` Contracts boundary. Implement it at `src/expiration/surviving_requirement_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Pin qualified obligations surviving expiry rather than dropping them by status. Close only the affected scope and keep explicitly surviving obligations open

# Integration

~~~text
qualified termination, expiry or release outcomes
   ↓
Contracts surviving requirement reference contract
   ↓
Contracts lifecycle and retained obligation readers
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish TerminationIncomplete / DischargeUnverified. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `operative_revision, action_ref, effective_time, outstanding_ids, receipt_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Terminate one segment effective tomorrow with an explicitly surviving warranty and an ongoing dispute. Preserve historical scope and the surviving items, and separate expiry, termination and extinguished obligations. Exercise the archived surviving requirement reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
