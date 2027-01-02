# temporal/mod.rs

## As built, 2027-01-01

When a fact takes effect, kept apart from when it was recorded.

## The design

# Ownership

This file owns the Ledger Core `temporal/mod` contract for authorized historical verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/temporal/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1179](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1179).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose financial business dates and recording cuts independently of a wall clock or sync engine.

Business-effective date and time of recording remain independent.

**File-specific invariant:** Combine effective and recorded time, original immutable revision and supplied correction references, not historical storage access. Direct owner-local child contracts: `approval_reference.rs.md`, `bitemporal/mod.rs.md`, `effective_date.rs.md`, `historical_classification.rs.md`, `historical_policy.rs.md`, `historical_rate.rs.md`, `recording_time.rs.md`, `revision_interval.rs.md`, `synchronisation_reference.rs.md`, `transaction_time.rs.md`, `valid_interval.rs.md`, `verification.rs.md`.

# Integration

```text
recorded cuts, effective dates and historical policy facts
   ↓
rust/crates/kernel/ledger-core/src/temporal/mod.rs
   ↓
authorized historical verifier
```

Logical typed contract: BusinessDate, RecordingCut, PolicyEdition, EffectiveInterval. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped temporal work. Read historical versions incrementally while maintaining one intended recorded cut. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read historical versions incrementally while maintaining one intended recorded cut. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MixedCut, UnknownCalendar, UnqualifiedHistory. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BusinessDate, RecordingCut, PolicyEdition, EffectiveInterval. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-02 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare an original as-known view and an explicitly later qualified effective view. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Toy same effective date initial report T1 and later correction recorded T3; as-known T2 differs later cut, preserve both.

Original acceptance trace: `LC99-02`. This is design qualification only; execution and owner acceptance remain NotRun.
