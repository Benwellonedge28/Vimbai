# Ownership

This file owns the security module surface contract for Runtime `security`. Planned Rust target `src/security/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1125. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:1125](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1125).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `admission_gate`, `context_binding`, `enforcement`, `entitlement_binding`, `evidence`, `policy_binding`, `revocation`, `secret_provider`, `secure_bootstrap`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Expose exactly context_binding.rs, enforcement.rs, admission_gate.rs, policy_binding.rs, entitlement_binding.rs, secret_provider.rs, secure_bootstrap.rs, revocation.rs, evidence.rs, protection/mod.rs, privacy/mod.rs child descriptors; current context, policy, enforcement, entitlement, evidence and revocation descriptions preserve independent owner grades and effect status. Unknown required proof blocks qualifying effect. Direct owner-local child contracts: `admission_gate.rs.md`, `context_binding.rs.md`, `enforcement.rs.md`, `entitlement_binding.rs.md`, `evidence.rs.md`, `policy_binding.rs.md`, `privacy/mod.rs.md`, `protection/mod.rs.md`, `revocation.rs.md`, `secret_provider.rs.md`, `secure_bootstrap.rs.md`.

# Integration

```text
Established Security and authority services
   ↓
security module surface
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

**File-specific proposed acceptance (NotRun):** Inspect toy security catalogue with required grade Unknown and operation NotRun. Retain all child descriptors and nonqualification without real policy or credential operations.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-b`. This is design qualification only; execution and owner acceptance remain NotRun.
