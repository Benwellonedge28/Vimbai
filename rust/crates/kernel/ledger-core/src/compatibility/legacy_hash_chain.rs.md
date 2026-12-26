> **Do not create this Rust file.** `src/integrity/hash_chains/legacy.rs` does this job ([specification](../integrity/mod.rs.md)). Every requirement below applies there. Reason:
> [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md), "How the two halves fit together".

# Ownership

This file owns the Ledger Core `compatibility/legacy_hash_chain` contract for existing adapter caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/compatibility/legacy_hash_chain.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1663](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1663).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep approved historical verifier and recorded format bindings for existing commitments; do not infer new guarantees.

Legacy response is retained but cannot supply newer authoritative grade on its own.

**File-specific invariant:** Legacy evidence descriptor retains recorded format edition, owner-supplied verification result and covered interval; compatibility view does not reinterpret verification grade or implement cryptographic mechanisms.

# Integration

```text
legacy immutable records and pinned mapping policy
   ↓
rust/crates/kernel/ledger-core/src/compatibility/legacy_hash_chain.rs
   ↓
existing adapter caller
```

Logical typed contract: LegacyVersion, RawMeaning, QualifiedMapping, Grade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped compatibility work. Bound translating work and preserve original payload only as authorized. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound translating work and preserve original payload only as authorized. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedVersion, LossOfPrecision, UnqualifiedResult. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with LegacyVersion, RawMeaning, QualifiedMapping, Grade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-11 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare golden legacy results with a stronger request requiring unavailable owner proof. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Mock historical evidence row claims complete under legacy label but has an interval pointer only; new descriptor requires explicit independent coverage metadata and reports incomplete, without performing verification.

Original acceptance trace: `LC99-11`. This is design qualification only; execution and owner acceptance remain NotRun.
