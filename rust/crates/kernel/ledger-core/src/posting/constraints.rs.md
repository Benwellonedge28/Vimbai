# src/posting/constraints.rs

## As built, 2027-01-01

The rules a posting must pass, each on its own: exact amounts, its Book, its structure, and the accounting decision it came with. The result names every rule and whether it held.

| Rule | Where it is tested |
| --- | --- |
| Every rule is reported and a missing decision fails alone | `every_rule_is_reported_and_a_missing_decision_fails_alone` in this file |

## The design

# Ownership

This file owns the Ledger Core `posting/constraints` contract for Ledger Services and durable adapter. Its source destination, `rust/crates/kernel/ledger-core/src/posting/constraints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:637](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L637).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Delegate governing Accounting treatment and enforce complete exact numerical and scope predicates independently.

Validated does not mean committed; adapter owns durability and compare-and-set execution.

**File-specific invariant:** Posting constraint record reports exact amount/currency, structural validity and supplied Accounting decision descriptors as independently required predicates.

# Integration

```text
qualified intent and version-scoped owner evidence
   ↓
rust/crates/kernel/ledger-core/src/posting/constraints.rs
   ↓
Ledger Services and durable adapter
```

Logical typed contract: OriginalOperation, ValidatedIntent, ExpectedState, EffectSet, CommitReceipt. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped posting work. Use finite effect sets before side effects and preserve original operation identity through interruption. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use finite effect sets before side effects and preserve original operation identity through interruption. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, Rejected, UnknownCommit. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OriginalOperation, ValidatedIntent, ExpectedState, EffectSet, CommitReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-04 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, lose the reply after durable commit and recover only by original operation and effect IDs. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Synthetic balanced amounts have missing classification evidence; pure predicate report keeps numerical result and missing decision distinct, no journal or actual accounting operation.

Original acceptance trace: `LC98-04`. This is design qualification only; execution and owner acceptance remain NotRun.
