# Ownership

This file owns the proposed `integration::payroll::mod` boundary at planned path `src/integration/payroll/mod.rs`.

Exact planned location: [pinned master](../../../CONTRACTS-DESIGN.md) line 2275; design only, not implementation or execution evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Provide qualified contract term references; Payroll owns wage and remittance actions. Do not infer actual effect from a dispatch, workflow outcome or matching amounts.

Reconciliation rule: Payroll references identify exact agreement edition and recognized payroll observations independently. Exact direct child contracts: `employment_reference.rs`, `remuneration_reference.rs`.

# Integration

```text
scoped Contracts facts and owner-verified outcomes
   ↓
integration::payroll::mod
   ↓
Payroll authorized owner port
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

File-specific proposed acceptance (NotRun): Agreement edition E1 includes compensation amount but no confirmed payroll run; report only the contract term.

See [V05](../../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v05). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
