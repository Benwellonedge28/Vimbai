> **Do not create this Rust file.** `src/posting/effect.rs` does this job ([specification](../posting/effect.rs.md)). Every requirement below applies there. Reason:
> [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md), "How the two halves fit together".

# Ownership

This file owns the Ledger Core `transaction/effect` contract for durable outcome resolver. Its source destination, `rust/crates/kernel/ledger-core/src/transaction/effect.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 698; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Represent immutable applied records distinct from requested effects and bind them to the same operation.

Same original input can retry; a different effect set under the same operation cannot.

Reconciliation rule: A requested change description and independently observed applied reference remain separate data fields.

# Integration

```text
immutable original intent and effect/attempt records
   ↓
rust/crates/kernel/ledger-core/src/transaction/effect.rs
   ↓
durable outcome resolver
```

Logical typed contract: OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped transaction work. Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IdentityConflict, IncompleteReceipt, UnknownCommit. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc100-transaction-effect

New local acceptance (NotRun): Synthetic request R describes USD 5 with effect reference absent; show request and unknown applied result without creating a record.

Historical reference LC98-04 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-04 acceptance (historical unresolved reference) (NotRun). In this module, retry same input, then changed input, and verify exactly one committed effect set. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
