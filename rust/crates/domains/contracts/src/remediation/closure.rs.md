# Ownership

This file owns the proposed `remediation::closure` Contracts boundary. Implement it at `src/remediation/closure.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1673; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Require qualified case disposition and preserve original finding and failed attempts. Retain assertions, verified findings and reviewed corrective outcomes independently.

Reconciliation rule: A closure request preserves the referenced remediation assessment and the earlier mitigation notes even if the request is pending.

# Integration

```text
allegation, applicable criteria and competent determination
   ↓
remediation::closure
   ↓
Contracts remedy or follow-up views
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish FindingUnverified / CureNotConfirmed. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `case_id, reviewed_edition, qualified_scope, disposition, evidence_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): Create fictional closure request CL1 with unresolved independent assessment; display pending request CL1 plus mitigation note N1 and assessment unknown.

See [L06](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l06). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
