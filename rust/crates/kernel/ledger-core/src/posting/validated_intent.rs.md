## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`validate_posting` refuses a history that holds another Book's entry, rather than treating that Book's operations as this Book's repeats or originals (`the_same_operation_id_in_two_books_posts_in_each_and_neither_sees_the_other` in `tests/foundation.rs`).

`validate_posting` checks scope, repeats, double entry and any reversal, in that order, and gives either `AlreadyPosted` or a `ValidatedIntent` carrying the format 1 commitment at the next place in the Book's history. A validated intent is not a receipt. Accounting does not call it yet; its posting path keeps the legacy chain until it moves.

| Rule | Where it is tested |
| --- | --- |
| From outside the kernel: unbalanced, changed and repeated entries | `an_unbalanced_entry_is_refused_and_nothing_is_written` in `rust/tests/financial-integrity/tests/posting_door.rs` |

# Ownership

This file owns the Ledger Core `posting/validated_intent` contract for Ledger Services and durable adapter. Its source destination, `rust/crates/kernel/ledger-core/src/posting/validated_intent.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:632](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L632).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind successful predicates to exact accepted inputs and expected state; changed input or stale state prevents reuse.

Validated does not mean committed; adapter owns durability and compare-and-set execution.

**File-specific invariant:** Validation result binds exact proposed input edition, supplied predicate outcomes and expected-state versions separately from receipt evidence.

# Integration

```text
qualified intent and version-scoped owner evidence
   ↓
rust/crates/kernel/ledger-core/src/posting/validated_intent.rs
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

**File-specific proposed acceptance (NotRun):** Mock validation result references edition E1 while current request is E2 with equal amounts; reader rejects treating old validation as current and performs no posting.

Original acceptance trace: `LC98-04`. This is design qualification only; execution and owner acceptance remain NotRun.
