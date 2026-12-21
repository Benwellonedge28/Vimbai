# Ownership

This file owns the proposed `approvals::mod` Contracts boundary. Implement it at `src/approvals/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1005; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Export versioned approval cases and verification, not authority granting. A changed revision cannot reuse the prior approval.

Reconciliation rule: An approval dossier stores a distinct reference and edition for each reviewed draft instead of copying a result to a newer one. Explicit child contracts: `approval_case.rs`, `approval_decision_reference.rs`, `approval_evidence.rs`, `approval_expiry.rs`, `approval_matrix_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_scope.rs`, `conditional_approval.rs`, `escalation_reference.rs`, `invalidation.rs`, `rejection.rs`, `revision_binding.rs`, `verification.rs`, `withdrawal.rs`.

# Integration

```text
competent decision owner and reviewed edition
   ↓
approvals::mod
   ↓
Contracts execution readiness
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ApprovalUnavailable / Invalidated. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `approval_id, reviewed_revision, action, scope, valid_until`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): For approval AP1 referencing A, add draft B and show B as lacking its own approval record while A retains AP1.

See [C07](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c07). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
