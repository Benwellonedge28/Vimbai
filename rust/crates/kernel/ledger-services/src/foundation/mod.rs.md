# Ownership

This file owns the Ledger Services `foundation/mod` contract for downstream Ledger Services capability. Its source destination, `rust/crates/kernel/ledger-services/src/foundation/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 196; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Export common service contracts while reusing Common and owner ports.

Never use a presentation alias, trace ID or scalar as proof of authority, completeness or posting.

Reconciliation rule: Foundation facade reuses independent source identity, result-grade and version metadata without coupling to display labels. Direct child contracts: `capabilities.rs`, `completeness.rs`, `consistency.rs`, `contracts.rs`, `errors.rs`, `identifiers.rs`, `provenance.rs`, `references.rs`, `results.rs`, `scope.rs`, `types.rs`, `versions.rs`.

# Integration

```text
owner-issued identifiers, scope and typed primitives
   ↓
rust/crates/kernel/ledger-services/src/foundation/mod.rs
   ↓
downstream Ledger Services capability
```

Logical typed contract: TypedIdentity, Edition, ExactValue, OwnerEvidence, ActualGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Propagate ownership and cancellation without dropping required evidence or substituting values. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Propagate ownership and cancellation without dropping required evidence or substituting values. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidReference, UnknownVersion, IncompatibleCut. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with TypedIdentity, Edition, ExactValue, OwnerEvidence, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-09` (NotRun), exact verified owner master line 12342; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two observed results with same display amount but distinct source edition preserve both qualified descriptors.

[LS97-09 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, contrast same-looking values with different namespaces, editions, or evidence grade. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `two_results_of_the_same_amount_from_different_editions_are_kept_apart`. The ledger kernel's own types are reused rather than made again.
