# Ownership

This file owns the application identity contract for Local Runtime `foundation`. Planned Rust target `src/foundation/application_identity.rs`. See pinned [design](../../LOCAL-RUNTIME-DESIGN.md) at pinned source line 436. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Keep stable app identity independent of installation and Book. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

Keep the declared application identity stable across separate installs and Books, without deriving any command entitlement or storage identity from the shared family identifier.

# Integration

```text
Versioned binary and local host metadata
   ↓
application identity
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

File-specific proposed acceptance (NotRun): Start two synthetic installations of the same declared app on different Books. Both report the same application reference and distinct installation/Book references, with no added grants from the common identifier.

Shared acceptance context: Apply [D147-L](../../../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-l) (NotRun). Reproduce existing CLI behavior and show requested, unavailable and verified actions separately. Exercise the stated invariant and assert exact original operation behavior.
