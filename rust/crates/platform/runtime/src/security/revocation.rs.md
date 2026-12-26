# Ownership

This file owns the revocation contract for Runtime `security`. Planned Rust target `src/security/revocation.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1133. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:1133](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1133).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Stop new work and recheck on recovery/reconnect; no stale capability preservation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Revocation observation preserves supplied current owner status and scope revision separately from task/connection availability; revoked or unknown evidence cannot qualify continuation.

# Integration

```text
Established Security and authority services
   ↓
revocation
   ↓
Runtime defensive admission
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible security work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by authorized scope, operation identity and owner decision version. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep private fields, secrets and broader credentials outside queues/logs; require current authority before effect and on resume.

# Errors

Use typed AuthorityDenied / AuthorityRevoked / ScopeMismatch / EvidenceMissing outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `subject_ref`, `operation_ref`, `scope`, `decision_ref`, `policy_rev`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-B](../../RUNTIME-ACCEPTANCE-147.md#d147-b) (NotRun). Use matching labels under another Book; deny with safe diagnostics and no new scoped effect. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Toy context C1 reported Revoked, task progress Staged, retain both and nonqualified continuation, no actual revoke or operation.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-b`. This is design qualification only; execution and owner acceptance remain NotRun.
