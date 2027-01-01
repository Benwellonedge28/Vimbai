# dimensions/mod.rs

## As built, 2027-01-01

The dimensions a line is tagged with. They are committed with the line and a reversal must carry the same.

## The design

# Ownership

This file owns the Ledger Core `dimensions/mod` contract for posting line validator. Its source destination, `rust/crates/kernel/ledger-core/src/dimensions/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 838; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose typed dimension constraints without maintaining reference catalogues.

Required assignments and allowed combinations must be proven against the declared schema.

Reconciliation rule: Dimension reference facade retains assigned, explicitly unassigned and unavailable observations as distinct presence states. Direct child contracts: `assignment.rs`, `canonical_order.rs`, `cardinality.rs`, `combination_constraints.rs`, `dimension_set.rs`, `reference.rs`, `required_dimensions.rs`, `schema_reference.rs`, `scope.rs`, `verification.rs`, `version.rs`.

# Integration

```text
versioned dimension definitions and scoped assignments
   ↓
rust/crates/kernel/ledger-core/src/dimensions/mod.rs
   ↓
posting line validator
```

Logical typed contract: DimensionId, SchemaEdition, ScopedAssignment, RequiredSet. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped dimensions work. Batch checking of assignments must preserve multiplicity, ownership and scope. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Batch checking of assignments must preserve multiplicity, ownership and scope. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingAssignment, WrongScope, InvalidCombination. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DimensionId, SchemaEdition, ScopedAssignment, RequiredSet. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC98-06` (NotRun), exact verified owner master line 2531; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Fixture A has dimension assignment D, B explicit unassigned and C unavailable; round-trip three distinct states without substituting a default.

[LC98-06 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, supply identical labels from a different scope or omit a required assignment. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
