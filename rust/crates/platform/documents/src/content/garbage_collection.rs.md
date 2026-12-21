<!-- Content / garbage collection; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `content/garbage_collection` contract for edition and attachment owners. Its implementation or test destination, `rust/crates/platform/documents/src/content/garbage_collection.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Require complete reference/retention coverage and writer fencing before releasing content; unknown reachability prevents disposal. Byte equivalence does not merge permissions, editions or retention obligations. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
authorized bytes and versioned content evidence
   ↓
Content / garbage collection
   ↓
edition and attachment owners
~~~

# Scalability

No semantic limit is imposed on eligible scoped content work. Validate ranges incrementally and never dispose content without confirmed reference coverage. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Validate ranges incrementally and never dispose content without confirmed reference coverage. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompleteContent, ByteMismatch, RetentionUnknown. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ContentRef, Length, EditionRef, RangeCoverage, ProviderReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-08: Given: Resuming an upload repeats an exact verified chunk, then sends changed bytes into an already accepted range. Expected: Exact repeat is idempotent. Conflicting overlap is refused and no durable complete document is advertised. Supplemental module check: Use duplicate bytes attached in two allowed contexts and remove only the scoped reference requested. At src/content/garbage_collection.rs, use an isolated fixture for this contract: Require complete reference/retention coverage and writer fencing before releasing content; unknown reachability prevents disposal. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
