<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `numbering/validation` contract for document issuance workflow. Its implementation or test destination, `rust/crates/platform/documents/src/numbering/validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/numbering/validation.rs` at line 636.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Check exact scope, scheme version and unique committed owner outcome before recognizing a final number. A provisional or reserved number must not be presented as issued.

# Integration

~~~text
approved issuing namespace and operation evidence
   ↓
Validation
   ↓
document issuance workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped numbering work. Use concurrent allocation with explicit safe conflict and retry outcomes. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use concurrent allocation with explicit safe conflict and retry outcomes. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for NamespaceConflict, StaleReservation, UnknownIssuance. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with IssuerRef, SeriesEdition, ReservationId, IssuedNumber, OperationId. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Two issuers each allocate display number 42 in distinct series; one reply is lost. Expected: The namespace keeps the allocations distinct. Read original operation to recover the issued number without allocating again.
