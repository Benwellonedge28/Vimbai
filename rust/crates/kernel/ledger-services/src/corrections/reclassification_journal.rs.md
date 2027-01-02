<!-- Reclassification Journal; planned design only, no implementation claimed. -->

# Ownership

This file owns reclassification journal within Ledger Services’ corrections boundary. Planned source: `rust/crates/kernel/ledger-services/src/corrections/reclassification_journal.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/corrections/reclassification_journal.rs` at line 737.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Require attributable source and destination line pairs under authorized classifications; a net-zero group can still change accounts. Cross-module requirement: do not overwrite original entries or treat pending proposals as posted deltas.

# Integration

~~~text
Accounting correction policy and independently committed Core receipts
   ↓
Reclassification Journal
   ↓
authorized historical or accounting reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped corrections records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; stream ordered lineage and finish only with pinned completeness. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for MissingOriginal, InvalidLineage, UnconfirmedEffect. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with OriginalEffect, CorrectionEffect, AppliedAmount, PolicyRef, RecordingCut. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: A USD 120 effect posted in March, followed by a durable USD −40 partial reversal recorded in April with a March effective date. One duplicated delivery has the same reversal effect ID. Expected: The March as-known view remains USD 120; the later qualified March effective view is USD 80. Duplicate delivery changes neither amount nor lineage. A pending reversal does not count. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `reclassification_journal.rs`. The ledger kernel's own types are reused rather than made again.
