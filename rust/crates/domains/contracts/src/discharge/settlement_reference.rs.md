<!-- Settlement Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `discharge::settlement_reference` Contracts boundary. Implement it at `src/discharge/settlement_reference.rs` after the corresponding qualified gates are available. The pinned owner design declares `src/discharge/settlement_reference.rs` at line 1804.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Distinguish permitted basis and verified qualified settlement from payment labels. Close only the affected scope and keep explicitly surviving obligations open.

# Integration

~~~text
qualified termination, expiry or release outcomes
   ↓
Settlement Reference evidence boundary
   ↓
Contracts lifecycle and retained obligation readers
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish TerminationIncomplete / DischargeUnverified. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `operative_revision, action_ref, effective_time, outstanding_ids, receipt_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

**Proposed; NotRun.** **NotRun.** Terminate one segment effective tomorrow with an explicitly surviving warranty and an ongoing dispute. Preserve historical scope and the surviving items, and separate expiry, termination and extinguished obligations. At the settlement reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Distinguish permitted basis and verified qualified settlement from payment labels. Compare source result, not an inferred write.
