<!-- Verification Report; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `portability/verification_report` contract for staged transfer verifier. The pinned owner design declares `src/portability/verification_report.rs` at line 1010.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Report separately readable, exact, complete, withheld and acceptable for owner review, never auto-activate. Parseability and matching counts are insufficient for semantic or identity equivalence.

# Integration

~~~text
authorized snapshot and typed portable members
   ↓
Verification Report
   ↓
staged transfer verifier
~~~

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

**Proposed; NotRun.** Given: A package decodes and round-trips USD 123456789012345678901.550001. Its history member points to a different original journal with an equal amount. Expected: Exact Money round-trip passes while semantic equivalence fails. No live import or activation follows from parseability. In this module, round-trip an edition with exact amounts and then substitute one equally valued but different linked destination identity. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `verification_report.rs`. The ledger kernel's own types are reused rather than made again.
