<!-- Relationship Version; planned design only, no implementation claimed. -->

# Ownership

This file owns relationship version within Ledger Services’ control accounts boundary. Planned source: `rust/crates/kernel/ledger-services/src/control_accounts/relationship_version.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/control_accounts/relationship_version.rs` at line 467.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Reject overlapping active intervals for the same relationship and preserve the version visible when the historical report was issued. Cross-module requirement: use cut-qualified membership and per-currency variance; a zero difference does not resolve a break.

# Integration

~~~text
Accounting-approved member mappings and Core balance evidence
   ↓
Relationship Version
   ↓
authorized control reconciler
~~~

# Scalability

No semantic limit is imposed on eligible scoped control accounts records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; partition member and discrepancy reads by cut and currency. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for IncomparableCut, UnverifiedMembership, OpenDiscrepancy. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with ScopedRelationship, ControlCut, SubsidiaryCut, ExactVariance, Coverage. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: At an authorized cut, control and subsidiary both total USD 100.00, but one expected customer was replaced by another equal-valued customer. Later an operator marks the discrepancy resolved without correcting or evidencing it. Expected: Keep signed variance zero, report membership mismatch and unresolved financial effect; never return qualified Reconciled. The earlier report remains unchanged. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `relationship_version.rs`. Tested by `overlapping_editions_are_refused_and_following_ones_are_not`. The ledger kernel's own types are reused rather than made again.
