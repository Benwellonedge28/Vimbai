# Ownership

This file owns the proposed `synchronisation::mod` boundary at planned path `src/synchronisation/mod.rs`.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 2580 for `rust/crates/domains/contracts/src/synchronisation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Expose Contracts-specific replication semantics, not underlying transport. Transport receipt is not authorized applied effect; reconcile original command.

Reconciliation rule: Synchronisation record surface keeps original source revision and reported delivery/applied states separate; no actual communications or commit authority. Exact local direct children: operation_manifest.rs, revision_reference.rs, pending_operations.rs, dependency_order.rs, duplicate_detection.rs, conflict_classification.rs, conflict_resolution.rs, authority_revalidation.rs, acknowledgement.rs, reconciliation.rs, federation/mod.rs.

Exact direct planned child contracts: `acknowledgement.rs.md`, `authority_revalidation.rs.md`, `conflict_classification.rs.md`, `conflict_resolution.rs.md`, `dependency_order.rs.md`, `duplicate_detection.rs.md`, `federation/mod.rs.md`, `operation_manifest.rs.md`, `pending_operations.rs.md`, `reconciliation.rs.md`, `revision_reference.rs.md`.

# Integration

```text
versioned and scoped local operations or authorized peers
   ↓
synchronisation::mod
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

File-specific proposed acceptance (NotRun): Imported record S1 has a transport acknowledgement reference, S2 has supplied applied-effect reference; label each distinctly and do not contact a peer or mutate a contract.

Case trace: [v07](../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v07).

See [V07](../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v07). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
