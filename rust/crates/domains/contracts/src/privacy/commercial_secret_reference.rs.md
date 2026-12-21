# Ownership

This file owns the proposed `privacy::commercial_secret_reference` boundary at planned path `src/privacy/commercial_secret_reference.rs`.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 2785 for `rust/crates/domains/contracts/src/privacy/commercial_secret_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces.

# Invariants

Expose only approved derived fields, never raw content in generic views. Scope access does not automatically authorize private document contents or export.

Reconciliation rule: opaque metadata reference carries its source edition and a supplied visibility grade without exposing document contents or deciding access

# Integration

```text
approved disclosure characterisation
   ↓
privacy::commercial_secret_reference
   ↓
authorized scoped views and exports
```

Resolve the verified scope and exact pinned revision before admitting a query, disclosure or potential effect.

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority.

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order.

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls.

# Errors

Expose typed DisclosureDenied / ConsentUnavailable dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads.

# Serialization

Use explicit versioned form with `data_scope, recipient, purpose, decision_ref, expiry`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic reference records share title; one classification unknown, one supplied withheld; readout displays only admitted metadata with no raw document body.

Case trace: [v03](../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v03).

See [V03](../../CONTRACTS-RUNTIME-AND-CUTOVER-ACCEPTANCE-119.md#v03). **NotRun.** Exercise this invariant with matching input, a closely related stale/missing input, and replay of the original identity. Assert that non-owner state did not change.
