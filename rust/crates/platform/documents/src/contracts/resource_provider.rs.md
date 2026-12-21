<!-- Resource Provider; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `contracts/resource_provider` contract for scoped adapter or application workflow. Its implementation or test destination, `rust/crates/platform/documents/src/contracts/resource_provider.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/contracts/resource_provider.rs` at line 386.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Acquire bounded classification, render, content and extraction permits independently and release on cancellation. Port success applies only to the claimed operation; durable outcomes need matching owner receipts.

# Integration

~~~text
authorized document operation and owner-port evidence
   ↓
Resource Provider
   ↓
scoped adapter or application workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped contracts work. Release leases on failure and recover original operation without duplicated effects. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Release leases on failure and recover original operation without duplicated effects. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedPort, UnknownEffect, WrongEdition. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OriginalOperation, ScopedIntent, ExpectedEdition, OwnerReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: The repository commits a document and its exact content link, but the upload response is lost. Expected: Re-read the original scoped operation and return the matching receipt. Do not create a second instance on retry.
