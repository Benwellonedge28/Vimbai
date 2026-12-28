# Ownership

This file owns the initialise contract for Local Runtime `cli/commands`. Planned Rust target `src/cli/commands/initialise.rs`. See pinned [design](../../../LOCAL-RUNTIME-DESIGN.md) at source line 499. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Use approved data directory and idempotently stage initial configuration without overwriting existing records. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Qualified local commands and approved owner providers
   ↓
initialise
   ↓
Local administrative outcomes
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible cli/commands work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by registered CLI schema, approved local profile/config revision and stable instance ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Accept only approved structured commands and paths; no arbitrary process execution or production effect in fixture.

# Errors

Use typed InvalidArguments / UnsupportedCapability / OperationBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `command_id`, `instance_ref`, `scope`, `owner_receipt`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-L](../../../../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l) (NotRun). Reproduce existing CLI behavior and show requested, unavailable and verified actions separately. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L499) declares this planned path. Nothing here asserts implemented behavior. Extend [D147-L](../../../../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l) using only scoped synthetic fixtures:

Initialize an empty temporary directory once; then send the same initialization command against the resulting instance directory. Return existing instance or explicit already-initialized state and preserve the original fixture data and ID.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
