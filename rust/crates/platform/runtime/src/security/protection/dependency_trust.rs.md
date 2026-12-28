# Ownership

This file owns the dependency trust contract for Runtime `security/protection`. Planned Rust target `src/security/protection/dependency_trust.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 1142. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:1142](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1142).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Call approved provenance checks without bypassing authority. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Dependency evidence report preserves supplied dependency reference/edition and independent qualification; missing mandatory owner observation keeps readiness unresolved.

# Integration

```text
Approved defensive runtime policy and health observations
   ↓
dependency trust
   ↓
Runtime containment gates
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible security/protection work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by authorized scope, operation identity and owner decision version. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep private fields, secrets and broader credentials outside queues/logs; require current authority before effect and on resume.

# Errors

Use typed AuthorityDenied / AuthorityRevoked / ScopeMismatch / EvidenceMissing outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `decision_ref`, `health_kind`, `policy_rev`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-B](../../../RUNTIME-ACCEPTANCE-147.md#d147-b) (NotRun). Use matching labels under another Book; deny with safe diagnostics and no new scoped effect. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Toy dependency D1 present and grade Unknown yields unqualified readiness without fetching or running dependency.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-b`. This is design qualification only; execution and owner acceptance remain NotRun.
