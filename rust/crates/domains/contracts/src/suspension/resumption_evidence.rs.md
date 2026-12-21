<!-- Resumption Evidence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `suspension::resumption_evidence` Contracts boundary. Implement it at `src/suspension/resumption_evidence.rs` after the corresponding qualified gates are available. The pinned owner design declares `src/suspension/resumption_evidence.rs` at line 1632.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Bind competent release of the original suspension to exact scope. A scoped pause does not terminate or suspend unrelated obligations.

# Integration

~~~text
qualified suspension or resumption decision
   ↓
Resumption Evidence evidence boundary
   ↓
Contracts effective-scope projection
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ResumptionBlocked / DecisionUnavailable. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `operation_id, scope, original_revision, decision_ref, effective_at`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

**Proposed; NotRun.** **NotRun.** Suspend only one obligation. Concurrent activity on unrelated obligation continues under valid authority; resume original only after verified decision tied to the applicable suspension. At the resumption evidence boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Bind competent release of the original suspension to exact scope. Compare source result, not an inferred write.
