# Ownership

This file owns the Documents `lifecycle/mod` contract for document reader or authorized workflow. Its implementation or test destination, `rust/crates/platform/documents/src/lifecycle/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 639; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose state transitions with distinct draft, issued, published and delivered outcomes.

Draft, approved, issued, published and delivered are separate facts.

Reconciliation rule: Expose document lifecycle record states and owner observations, never infer issue/publication from draft. Direct verified child set: states.rs, transitions.rs, guards.rs, creation.rs, submission.rs, issuance.rs, publication.rs, amendment.rs, cancellation.rs, supersession.rs, expiration.rs, withdrawal.rs, deletion.rs, restoration.rs.

# Integration

```text
exact edition, current decision and actual owner receipts
   ↓
rust/crates/platform/documents/src/lifecycle/mod.rs
   ↓
document reader or authorized workflow
```

Logical typed contract: DocumentEdition, ExpectedRevision, DecisionRef, LifecycleReceipt. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped lifecycle work. Never conflate cancellation of work with rollback of a committed owner effect. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Never conflate cancellation of work with rollback of a committed owner effect. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleRevision, HoldActive, UnknownOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DocumentEdition, ExpectedRevision, DecisionRef, LifecycleReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Edition A issued, amended edition B has no receipt; preserve A issued and B pending.

[DOC100-10 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, amend an issued edition and verify prior bytes, approvals and delivery history remain unchanged. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
