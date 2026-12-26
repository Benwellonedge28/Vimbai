# Ownership

This file owns the installation identity contract for Local Runtime `foundation`. Planned Rust target `src/foundation/installation_identity.rs`. See pinned [design](../../LOCAL-RUNTIME-DESIGN.md) at pinned source line 438. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Use scoped stable local installation ID across upgrades without deriving permissions. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

A supported local upgrade keeps its explicit same-installation identity while a clean new installation starts with a different reference; neither event confers Book permissions.

# Integration

```text
Versioned binary and local host metadata
   ↓
installation identity
   ↓
Local runtime identity and context
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible foundation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by registered CLI schema, approved local profile/config revision and stable instance ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Accept only approved structured commands and paths; no arbitrary process execution or production effect in fixture.

# Errors

Use typed InvalidArguments / UnsupportedCapability / OperationBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `application_ref`, `instance_ref`, `profile_rev`, `scope`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

File-specific proposed acceptance (NotRun): Upgrade fixture installation I1 from release R1 to R2 and retain I1. Create independent fixture I2 under R2 and verify that it does not inherit I1's Book scope merely because the app and version match.

Shared acceptance context: Apply [D147-L](../../../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l) (NotRun). Reproduce existing CLI behavior and show requested, unavailable and verified actions separately. Exercise the stated invariant and assert exact original operation behavior.
