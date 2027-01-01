# Ownership

This file owns the Ledger Services `portability/import_inspection` contract for staged transfer verifier. Its source destination, `rust/crates/kernel/ledger-services/src/portability/import_inspection.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1006; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Stage and inspect typed contents under format, scope, resource and evidence policies; do not publish or mutate active data.

Parseability and matching counts are insufficient for semantic or identity equivalence.

Reconciliation rule: Imported-package inspection results distinguish encoding readability and semantic membership agreement without publishing data.

# Integration

```text
authorized snapshot and typed portable members
   ↓
rust/crates/kernel/ledger-services/src/portability/import_inspection.rs
   ↓
staged transfer verifier
```

Logical typed contract: PortableRef, FormatEdition, ScopedMember, RelationshipEndpoint, Coverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped portability work. Inspect staged members using bounded work and explicit coverage; do not write the active data set. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Inspect staged members using bounded work and explicit coverage; do not write the active data set. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedFormat, IdentityConflict, IncompleteTransfer. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PortableRef, FormatEdition, ScopedMember, RelationshipEndpoint, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-03` (NotRun), exact verified Candidate 100 owner master line 12330; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A package decodes but references unexpected member Z; return readable and membership mismatch without active record change.

[LS97-03 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, round-trip an edition with exact amounts and then substitute one equally valued but different linked destination identity. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `import_inspection.rs`. The ledger kernel's own types are reused rather than made again.
