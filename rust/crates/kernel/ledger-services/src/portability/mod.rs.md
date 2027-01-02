# Ownership

This file owns the Ledger Services `portability/mod` contract for staged transfer verifier. Its source destination, `rust/crates/kernel/ledger-services/src/portability/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 995; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose portable financial manifest and inspection contracts without authorizing export or importing live changes.

Parseability and matching counts are insufficient for semantic or identity equivalence.

Reconciliation rule: Portable inspection facade preserves encoding-readability and source-target mapping observations as distinct grades. Direct child contracts: `account_manifest.rs`, `evidence_manifest.rs`, `export_completeness.rs`, `export_reader.rs`, `financial_manifest.rs`, `history_manifest.rs`, `identity_preservation.rs`, `import_inspection.rs`, `journal_manifest.rs`, `migration_equivalence.rs`, `portable_reference.rs`, `relationship_manifest.rs`, `snapshot_manifest.rs`, `source_destination_comparison.rs`, `verification_report.rs`.

# Integration

```text
authorized snapshot and typed portable members
   ↓
rust/crates/kernel/ledger-services/src/portability/mod.rs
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

Historical named case `LS97-03` (NotRun), exact verified owner master line 12330; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic package decodes but target mapping points to wrong identity; display readability and mapping mismatch separately.

[LS97-03 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, round-trip an edition with exact amounts and then substitute one equally valued but different linked destination identity. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
