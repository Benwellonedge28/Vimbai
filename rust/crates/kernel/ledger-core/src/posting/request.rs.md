# src/posting/request.rs

## As built, 2027-01-01

A posting request as proposed: the operation, its Book, the exact content digest, the policies it relies on and the editions it expects. It is a proposal; nothing in it says it was posted.

| Rule | Where it is tested |
| --- | --- |
| A request pins the exact content it proposes | `a_request_pins_the_exact_content_it_proposes` in this file |

## The design

# Ownership

This file owns the Ledger Core `posting/request` contract for Ledger Services and durable adapter. Its source destination, `rust/crates/kernel/ledger-core/src/posting/request.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:629](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L629).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind original operation ID, scope, immutable payload edition, policy references and expected state.

Validated does not mean committed; adapter owns durability and compare-and-set execution.

**File-specific invariant:** Posting request descriptor retains original operation identity, scope, exact payload edition and expected-state references as immutable proposal metadata.

# Integration

```text
qualified intent and version-scoped owner evidence
   ↓
rust/crates/kernel/ledger-core/src/posting/request.rs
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

**File-specific proposed acceptance (NotRun):** Two synthetic requests reuse operation label but have different payload revision IDs; pure comparison marks conflict and does not authorize or execute a posting.

Original acceptance trace: `LC98-04`. This is design qualification only; execution and owner acceptance remain NotRun.
