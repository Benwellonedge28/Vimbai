# Ownership

This file owns context within Ledger Services’ reconciliation boundary. Planned source: `rust/crates/kernel/ledger-services/src/reconciliation/context.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:509](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L509).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Recheck current scope before reading each source; carry historical policy revision separately from present read authorization.

Cross-module requirement: never auto-select tied eligible rows or apply settlement.

**File-specific invariant:** Reconciliation context descriptor preserves source-cut and historic policy reference independently from supplied current-review metadata; no source read or allocation by catalogue.

# Integration

```text
authorized source owners and stable comparison policy
   ↓
rust/crates/kernel/ledger-services/src/reconciliation/context.rs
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

LS95-02 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

**File-specific proposed acceptance (NotRun):** Two synthetic reconciliation contexts cite equal totals but different cut IDs, one lacks supplied current-review pointer. Reader preserves separate metadata and no settlement.

Original acceptance trace: `LS95-02`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `context.rs`. The ledger kernel's own types are reused rather than made again.
