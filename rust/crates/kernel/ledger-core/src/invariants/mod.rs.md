## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `double_entry`. The other invariant groups are not built yet.

# Ownership

This file owns the Ledger Core `invariants/mod` contract for kernel validation engine. Its source destination, `rust/crates/kernel/ledger-core/src/invariants/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:429](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L429).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish authoritative pure invariant evaluation and composition boundaries.

Mandatory predicates are independent and each controls only its asserted property.

**File-specific invariant:** Compose double-entry structure, exact conservation, scope, identity and immutable history evidence; balancing alone is insufficient. Direct owner-local child contracts: `catalogue.rs.md`, `composition.rs.md`, `conservation/mod.rs.md`, `double_entry/mod.rs.md`, `evaluation.rs.md`, `history/mod.rs.md`, `identity/mod.rs.md`, `invariant_id.rs.md`, `scope/mod.rs.md`, `violations.rs.md`.

# Integration

```text
versioned declared effect and exact financial inputs
   ↓
rust/crates/kernel/ledger-core/src/invariants/mod.rs
   ↓
kernel validation engine
```

Logical typed contract: InvariantId, RequiredSet, CheckedInputs, PredicateOutcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped invariants work. Short-circuit only when resulting check coverage is reported accurately. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Short-circuit only when resulting check coverage is reported accurately. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for RequiredCheckNotRun, Violation, Indeterminate. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with InvariantId, RequiredSet, CheckedInputs, PredicateOutcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-02 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, supply balanced amounts with one unmet or indeterminate required predicate. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Toy exact opposing totals but missing Book/account source context; incomplete, not valid.

Original acceptance trace: `LC98-02`. This is design qualification only; execution and owner acceptance remain NotRun.
