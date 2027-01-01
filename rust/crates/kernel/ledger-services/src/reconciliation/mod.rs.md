# Ownership

This file owns reconciliation interface composition within Ledger Services’ reconciliation boundary. Planned source: `rust/crates/kernel/ledger-services/src/reconciliation/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:507](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L507).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose evidence-fed matching and resumable sessions; exclude posting and settlement actions from its API.

Cross-module requirement: never auto-select tied eligible rows or apply settlement.

**File-specific invariant:** Reconciliation catalogue retains source-cut, candidate descriptor, documented ambiguity and supplied owner-result reference independently, never automatically matches or applies settlement. Exact owning direct interfaces: request.rs, context.rs, result.rs, session.rs, reconciliation_reference.rs, evidence.rs, variance.rs, tolerance_policy.rs, completeness.rs, consistency.rs, matching/mod.rs, discrepancies/mod.rs, sessions/mod.rs, verification/mod.rs. Direct owner-local child contracts: `completeness.rs.md`, `consistency.rs.md`, `context.rs.md`, `evidence.rs.md`, `reconciliation_reference.rs.md`, `request.rs.md`, `result.rs.md`, `session.rs.md`, `tolerance_policy.rs.md`, `variance.rs.md`.

# Integration

```text
authorized source owners and stable comparison policy
   ↓
rust/crates/kernel/ledger-services/src/reconciliation/mod.rs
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

**File-specific proposed acceptance (NotRun):** Two mock candidate descriptors share amount but different original source IDs; ambiguity remains unresolved in view and no allocation or settlement occurs.

Original acceptance trace: `LS95-02`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
