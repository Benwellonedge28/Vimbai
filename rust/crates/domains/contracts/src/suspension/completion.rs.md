# Ownership

This file owns the proposed `suspension::completion` Contracts boundary. Implement it at `src/suspension/completion.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 1633; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Persist effective suspension or resumption transitions, with original and residual obligations intact. A scoped pause does not terminate or suspend unrelated obligations.

Reconciliation rule: Completion record metadata names the originating pause request, externally recorded completion reference and source edition as separate fields.

# Integration

```text
qualified suspension or resumption decision
   ↓
suspension::completion
   ↓
Contracts effective-scope projection
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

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

File-specific acceptance (NotRun): For synthetic completion record C1 linked S2, inspect S1; S1 lacks C1 and retains original request record without copied completion metadata.

See [L05](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l05). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
