<!-- Ledger Services migration requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `compatibility/migration_requirements` contract for authorized compatibility caller. Its source destination, `rust/crates/kernel/ledger-services/src/compatibility/migration_requirements.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require old/new scope, documented semantic differences, representative golden fixtures and explicit cutover/rollback evidence. Legacy readability does not upgrade the evidence grade or silently select protected behavior.

# Integration

~~~text
legacy request or stored record plus pinned adapter policy
   ↓
Ledger Services migration requirements
   ↓
authorized compatibility caller
~~~

# Scalability

No semantic limit is imposed on eligible scoped compatibility work. Keep migration/shadow work bounded and preserve old readback on failure. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep migration/shadow work bounded and preserve old readback on failure. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnmappableLegacy, IncompatibleVersion, UnqualifiedOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with LegacyVersion, RawMeaning, MappedEdition, Grade, UnsupportedFields. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LS97-07 acceptance (NotRun). In this module, compare golden legacy shape with a stronger request where required owner evidence is absent. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LS97-07: Given: A legacy document has a posted state and embedded history, but the same operation has no verified Core receipt in the qualified read. Expected: Preserve legacy representation; independent ledger status stays Unknown, without a second posting or inferred reversal.

## As built, 2027-01-01

Built in `migration_requirements.rs`. The ledger kernel's own types are reused rather than made again.
