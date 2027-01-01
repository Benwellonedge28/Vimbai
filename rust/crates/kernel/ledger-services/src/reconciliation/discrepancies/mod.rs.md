# Ownership

This file owns discrepancies interface composition within Ledger Services’ reconciliation boundary. Planned source: `rust/crates/kernel/ledger-services/src/reconciliation/discrepancies/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 526; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose typed discrepancy constructors without synthesizing corrections or financial actions.

Cross-module requirement: never auto-select tied eligible rows or apply settlement.

Reconciliation rule: Discrepancy facade preserves unmatched member and incomparable basis as distinct findings. Direct child contracts: `amount_mismatch.rs`, `classification_mismatch.rs`, `currency_mismatch.rs`, `duplicate_record.rs`, `missing_record.rs`, `scope_mismatch.rs`, `timing_difference.rs`.

# Integration

```text
authorized source owners and stable comparison policy
   ↓
rust/crates/kernel/ledger-services/src/reconciliation/discrepancies/mod.rs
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

File-specific proposed acceptance (NotRun): Fixture one has missing member and another wrong currency basis; return distinct diagnostic kinds.

LS95-02 (NotRun), in the owning [Ledger Services design](../../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
