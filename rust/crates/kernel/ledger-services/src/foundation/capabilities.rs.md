# Ownership

This file owns the Ledger Services `foundation/capabilities` contract for downstream Ledger Services capability. Its source destination, `rust/crates/kernel/ledger-services/src/foundation/capabilities.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 202; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose observed capability and actual grade separate from configuration requests or supported interface names.

Never use a presentation alias, trace ID or scalar as proof of authority, completeness or posting.

Reconciliation rule: Requested capability, interface declaration and independently observed result grade are separate attributes.

# Integration

```text
owner-issued identifiers, scope and typed primitives
   ↓
rust/crates/kernel/ledger-services/src/foundation/capabilities.rs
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

Historical named case `LS97-09` (NotRun), exact verified Candidate 100 owner master line 12342; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A read request names snapshot feature C but its provider observation is unavailable; return requested C and actual grade unknown.

[LS97-09 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, contrast same-looking values with different namespaces, editions, or evidence grade. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `capabilities.rs`. Tested by `a_feature_the_provider_said_nothing_of_is_requested_and_unknown`. The ledger kernel's own types are reused rather than made again.
