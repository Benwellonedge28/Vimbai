# Ownership

This file owns the proposed `milestones::mod` Contracts boundary. Implement it at `src/milestones/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1406; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose milestones and evidence without automatic billing or reporting authority. Keep delivery, acceptance, billing, settlement and posting distinct.

Reconciliation rule: Milestone projection identifies delivered and accepted artifacts by the milestone's own identifier, leaving the outstanding quantities distinct. Explicit child contracts: `acceptance_reference.rs`, `billing_trigger_reference.rs`, `certification_reference.rs`, `completion_evidence.rs`, `milestone_dependency.rs`, `milestone_reference.rs`, `milestone_requirement.rs`, `milestone_revision.rs`, `progress_reference.rs`, `reconciliation.rs`.

# Integration

```text
authorized operations and acceptance evidence
   ↓
milestones::mod
   ↓
Contracts qualification and Invoicing intent
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish EvidenceMissing / QuantityMismatch. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `delivery_id, criterion_edition, typed_quantity, disposition_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): For milestone M1 expected 10, observed 9 and accepted 7, report outstanding 3 with original acceptance reference.

See [L02](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l02). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
