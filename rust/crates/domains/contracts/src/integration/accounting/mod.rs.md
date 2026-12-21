# Ownership

This file owns the proposed `integration::accounting::mod` boundary at planned path `src/integration/accounting/mod.rs`.

Exact planned location: [pinned master](../../../CONTRACTS-DESIGN.md) line 2239; design only, not implementation or execution evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Hand off facts and consume owner receipts, preserving Accounting authority. Do not infer actual effect from a dispatch, workflow outcome or matching amounts.

Reconciliation rule: Accounting handoff only carries independently labeled obligation and acceptance evidence, never recognition inferred from agreement status. Exact direct child contracts: `amendment_fact.rs`, `contract_fact.rs`, `obligation_fact.rs`, `performance_fact.rs`, `recognition_outcome.rs`, `termination_fact.rs`.

# Integration

```text
scoped Contracts facts and owner-verified outcomes
   ↓
integration::accounting::mod
   ↓
Accounting authorized owner port
```

Resolve the verified scope and exact pinned revision before admitting a query, disclosure or potential effect.

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority.

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order.

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls.

# Errors

Expose typed AuthorityUnavailable / OutcomeUnknown dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads.

# Serialization

Use explicit versioned form with `owner, original_operation, expected_effect, outcome_locator`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation.

# Testing

File-specific proposed acceptance (NotRun): Agreement A marked active with no recognized-accounting receipt; report active agreement and missing recognition separately.

See [V05](../../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v05). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
