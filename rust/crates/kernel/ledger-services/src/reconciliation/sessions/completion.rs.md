<!-- Completion; planned design only, no implementation claimed. -->

# Ownership

This file owns sessions / completion within Ledger Services’ reconciliation boundary. Planned source: `rust/crates/kernel/ledger-services/src/reconciliation/sessions/completion.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/reconciliation/sessions/completion.rs` at line 538.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Require closed ranges and explicit dispositions under the same session revision; commit completion with a compare-and-set. Cross-module requirement: never auto-select tied eligible rows or apply settlement.

# Integration

~~~text
authorized source owners and stable comparison policy
   ↓
Completion
   ↓
authorized exception reviewer
~~~

# Scalability

No semantic limit is imposed on eligible scoped reconciliation records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; checkpoint examined ranges and never advance over uncommitted dispositions. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for Ambiguous, IncompleteCoverage, Conflict. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with SessionId, MatchPolicy, SourcePair, Checkpoint, Discrepancy. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: Two same-day eligible statement rows share reference R7 and each has exact USD 20.00. The reconciliation process stops after fetching them and retries with the original session and policy. Expected: Return Ambiguous with both stable row IDs, no automatic clearing. Resume the committed checkpoint without double-counting or advancing over an uncommitted disposition. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `completion.rs`. Tested by `a_session_with_a_row_unplaced_or_a_stale_revision_does_not_finish`. The ledger kernel's own types are reused rather than made again.
