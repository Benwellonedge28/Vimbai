# Ownership

This file owns matching interface composition within Ledger Services’ reconciliation boundary. Planned source: `rust/crates/kernel/ledger-services/src/reconciliation/matching/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 518; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose candidate strategies with no hidden strategy fallback after ambiguity.

Cross-module requirement: never auto-select tied eligible rows or apply settlement.

Reconciliation rule: Matching facade retains ambiguous candidate evidence rather than automatically selecting a tied candidate. Direct child contracts: `ambiguity.rs`, `candidate.rs`, `date_constraints.rs`, `exact_amount_match.rs`, `identity_match.rs`, `reference_match.rs`, `unmatched.rs`.

# Integration

```text
authorized source owners and stable comparison policy
   ↓
rust/crates/kernel/ledger-services/src/reconciliation/matching/mod.rs
   ↓
authorized exception reviewer
```

Carry typed context and output provenance through existing owner ports: SessionId, MatchPolicy, SourcePair, Checkpoint, Discrepancy. These names describe logical roles, not available Rust symbols.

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

Historical named case `LS95-02` (NotRun), exact verified owner master line 12385; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic source rows equally match requested label and amount but have different IDs; return both and ambiguity.

LS95-02 (NotRun), in the owning [Ledger Services design](../../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `two_rows_with_the_same_reference_and_amount_are_a_tie_for_a_person`, `a_row_with_no_partner_is_unmatched_only_when_the_whole_range_was_read`, `a_reference_match_is_taken_once`. The ledger kernel's own types are reused rather than made again.
