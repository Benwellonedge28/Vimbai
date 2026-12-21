# Ownership

This file owns the proposed `synchronisation::federation::mod` boundary at planned path `src/synchronisation/federation/mod.rs`.

Exact repository placement verified against [pinned master](../../../CONTRACTS-DESIGN.md) line 2592 for `rust/crates/domains/contracts/src/synchronisation/federation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Expose scoped exchange contracts without federation-wide writer or grant. Transport receipt is not authorized applied effect; reconcile original command.

Reconciliation rule: federated catalogue retains originating revision and observed completion metadata without remote request or commit claim; direct owner interfaces are exactly peer_reference.rs, contract_exchange.rs, proposal_exchange.rs, counterproposal_exchange.rs, acceptance_exchange.rs, execution_evidence_exchange.rs, amendment_exchange.rs, notice_exchange.rs, evidence_verification.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `acceptance_exchange.rs.md`, `amendment_exchange.rs.md`, `contract_exchange.rs.md`, `counterproposal_exchange.rs.md`, `evidence_verification.rs.md`, `execution_evidence_exchange.rs.md`, `notice_exchange.rs.md`, `peer_reference.rs.md`, `proposal_exchange.rs.md`.

# Integration

```text
versioned and scoped local operations or authorized peers
   ↓
synchronisation::federation::mod
   ↓
Contracts command and reconciliation ports
```

Resolve the verified scope and exact pinned revision before admitting a query, disclosure or potential effect.

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority.

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order.

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls.

# Errors

Expose typed Conflict / AuthorityStale dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads.

# Serialization

Use explicit versioned form with `scoped_operation, expected_revision, dependency_ids, outcome_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation.

# Testing

File-specific proposed acceptance (NotRun): Two imported snapshots have the same count but distinct source editions and interrupted versus complete status; preserve distinct coverage.

Case trace: [v07](../../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v07).

See [V07](../../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v07). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
