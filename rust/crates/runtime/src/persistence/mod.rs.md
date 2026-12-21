# Ownership

This file owns the persistence module surface contract for Runtime `persistence`. Planned Rust target `src/persistence/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 902. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `backup_coordination`, `durability_gate`, `migration_binding`, `ownership`, `readiness`, `restore_coordination`, `storage_pressure`, `store_lifecycle`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Authorized durable store providers
   ↓
persistence module surface
   ↓
Storage readiness and coordination
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible persistence work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `store_ref`, `scope`, `migration_rev`, `durability`, `status`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-D](../../RUNTIME-ACCEPTANCE-147.md#d147-d) (NotRun). Reconcile uncertain commit by original ID, and require independently verified restore before readiness. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L902) declares this planned module, not an active implementation. Extend [D147-D](../../RUNTIME-ACCEPTANCE-147.md#d147-d) using isolated synthetic fixtures only.

Use an isolated owner fixture to interrupt before and after durable persistence under the same original scoped intent. Exact readback distinguishes absent and committed; failed readback stays unknown and prevents a new write or recovery activation.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
