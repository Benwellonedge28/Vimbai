# Ownership

This file owns related transactions within Ledger Services’ transaction trace boundary. Planned source: `rust/crates/kernel/ledger-services/src/transaction_trace/related_transactions.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 717; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Show reason for each relation and do not follow a date or label match as authoritative identity.

Cross-module requirement: preserve typed provenance and limit coverage without disclosing restricted counterparties.

Reconciliation rule: Relation reason and member identity remain explicit rather than matching by display label.

# Integration

```text
authorized source owners and Ledger Core receipts
   ↓
rust/crates/kernel/ledger-services/src/transaction_trace/related_transactions.rs
   ↓
authorized trace reader
```

Carry typed context and output provenance through existing owner ports: TraceScope, TypedNodeId, LinkProof, Coverage, ReadCut. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped transaction trace records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; bound the frontier and resume from a scoped cursor with visited-node tracking. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for UnavailableEdge, StaleCut, LimitedScope. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with TraceScope, TypedNodeId, LinkProof, Coverage, ReadCut. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

## ls100-transaction-trace-related-transactions

New local acceptance (NotRun): Two candidate relations share date and caption but have different source IDs; preserve both descriptive candidates without alias merge.

Historical reference LS95-03 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS95-03 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `related_transactions.rs`. The ledger kernel's own types are reused rather than made again.
