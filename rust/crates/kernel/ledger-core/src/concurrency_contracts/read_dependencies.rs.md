# src/concurrency_contracts/read_dependencies.rs

## As built, 2027-01-01

Everything a proposal read and relied on, with the edition read. These become the expected state the store checks at commit.

| Rule | Where it is tested |
| --- | --- |
| What was read is what the commit expects | `what_was_read_is_what_the_commit_expects` in this file |

## The design

# Ownership

This file owns the Ledger Core `concurrency_contracts/read_dependencies` contract for atomic posting or reversal executor. Its source destination, `rust/crates/kernel/ledger-core/src/concurrency_contracts/read_dependencies.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1216; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record which reads and versions financial validation relied on for recheck after a conflict.

Pure validation describes the required concurrent behavior; adapters actually enforce it.

Reconciliation rule: Each observed validation result retains the exact source-reference editions used to determine it.

# Integration

```text
expected owner state and adapter transaction evidence
   ↓
rust/crates/kernel/ledger-core/src/concurrency_contracts/read_dependencies.rs
   ↓
atomic posting or reversal executor
```

Logical typed contract: ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped concurrency contracts work. Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, FenceMismatch, Conflict. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc100-concurrency-contracts-read-dependencies

New local acceptance (NotRun): Two reads reference account A editions 2 and 3; diagnostic for previous validation retains edition 2 instead of silently applying edition 3.

Historical reference LC98-09 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-09 acceptance (historical unresolved reference) (NotRun). In this module, race two consumers of a one-time effect and re-read actual durable results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
