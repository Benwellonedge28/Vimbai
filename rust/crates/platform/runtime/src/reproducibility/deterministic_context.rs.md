<!-- Deterministic context; planned design only, no implementation claimed. -->

# Ownership

This file owns the deterministic context contract for Runtime `reproducibility`. Planned Rust target `src/reproducibility/deterministic_context.rs`. See pinned design at source line 1060. This contract does not claim the target is already implemented. The pinned owner design declares `src/reproducibility/deterministic_context.rs` at line 1279.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Freeze timing/policy/resource fixtures as explicit inputs. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved runtime profiles and durable decisions
   ↓
Deterministic context
   ↓
Deterministic replay contracts
~~~

# Scalability

No semantic limit is imposed on eligible reproducibility work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `manifest_ref`, `scope`, `operation_id`, `edition`, `result`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Module assertion: Re-run the local draft projection after reply loss with pinned clock and resource fixtures. Repeated observations do not create a new operation identity.
