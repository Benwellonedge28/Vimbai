# Ownership

This file owns the proposed `assignments::mod` Contracts boundary. Implement it at `src/assignments/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1568; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose assignment of rights independently of delegation and novation. Do not shift unaffected rights or obligations or remove retained responsibility.

Reconciliation rule: Administrative assignment references include the original agreement and the assigned scope independently of the successor's document identity. Explicit child contracts: `assigned_right_reference.rs`, `assignee_reference.rs`, `assignment_evidence.rs`, `assignment_request.rs`, `assignment_restriction.rs`, `assignor_reference.rs`, `completion.rs`, `consent_requirement.rs`, `notice_reference.rs`.

# Integration

```text
verified party and authority evidence
   ↓
assignments::mod
   ↓
Contracts rights and obligations register
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ConsentMissing / RevisionConflict. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `source_edition, operative_scope, consent_ref, successor_or_agent_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): Reference simulated delegated task T2 from agreement A; list A and T2 as distinct records without duplicating the original agreement.

See [L04](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l04). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
