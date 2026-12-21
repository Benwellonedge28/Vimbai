<!-- Contracts operation recovery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `recovery::operation_recovery` boundary at planned path `src/recovery/operation_recovery.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Verify original request binding and committed outcome before permitted replay. Compare original operation and authoritative active state before reopening any effect

# Integration

~~~text
qualified original outcome and immutable history
   ↓
Contracts operation recovery contract
   ↓
Contracts operational reopening gate
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed ReopenBlocked / OutcomeUnknown dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `original_operation, recovery_cut, active_pointer, validation_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Terminate worker after authoritative execution commits but before response. Recovery by original identity returns that durable result with no second execution. An unverified rebuilt operative pointer prevents reopening writes. Check the archived operation recovery invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
