# compatibility/mod.rs

## As built, 2027-01-01

What older callers and older data keep. Historical stamps verify forever; older functions stay until their callers have moved.

## The design

# Ownership

This file owns the Ledger Core `compatibility/mod` contract for existing adapter caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/compatibility/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1659](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1659).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose legacy interfaces explicitly so historic readers are preserved without authoritative grade promotion.

Legacy response is retained but cannot supply newer authoritative grade on its own.

**File-specific invariant:** Compatibility catalogue retains historic version and recorded evidence grade separately from current qualification; no automatic promotion of legacy labels. Exact owning direct interfaces: legacy_double_entry.rs, legacy_journal_line.rs, legacy_validation_report.rs, legacy_hash_chain.rs, legacy_reversal.rs, legacy_analytics.rs, amount_conversion.rs, response_compatibility.rs, historical_formats.rs, version_negotiation.rs, deprecation.rs, migration_requirements.rs, verification.rs. Direct owner-local child contracts: `amount_conversion.rs.md`, `deprecation.rs.md`, `historical_formats.rs.md`, `legacy_analytics.rs.md`, `legacy_double_entry.rs.md`, `legacy_hash_chain.rs.md`, `legacy_journal_line.rs.md`, `legacy_reversal.rs.md`, `legacy_validation_report.rs.md`, `migration_requirements.rs.md`, `response_compatibility.rs.md`, `verification.rs.md`, `version_negotiation.rs.md`.

# Integration

```text
legacy immutable records and pinned mapping policy
   ↓
rust/crates/kernel/ledger-core/src/compatibility/mod.rs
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

**File-specific proposed acceptance (NotRun):** Two mock versions supply equal balance labels but only one has complete independent current coverage. Reader exposes legacy compatibility values and separate qualifier, no financial effect.

Original acceptance trace: `LC99-11`. This is design qualification only; execution and owner acceptance remain NotRun.
