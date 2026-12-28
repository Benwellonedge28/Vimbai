<!-- Fault domain; planned design only, no implementation claimed. -->

# Ownership

This file owns the fault domain contract for Runtime `isolation`. Planned Rust target `src/isolation/fault_domain.rs`. See pinned design at source line 670. This contract does not claim the target is already implemented. The pinned owner design declares `src/isolation/fault_domain.rs` at line 779.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Declare which resources share failure, report adjacent impact. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized workload/tenant scopes
   ↓
Fault domain
   ↓
Runtime isolation checks
~~~

# Scalability

No semantic limit is imposed on eligible isolation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by authorized scope, operation identity and owner decision version. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep private fields, secrets and broader credentials outside queues/logs; require current authority before effect and on resume.

# Errors

Use typed AuthorityDenied / AuthorityRevoked / ScopeMismatch / EvidenceMissing outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `instance_ref`, `tenant_ref`, `budget`, `policy_rev`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Under fixture Book A authorize labeled task X using Security decision 5. Book B has the same label X but different ID and scope; deny reuse. When decision 6 revokes entry, disable new claims and preserve already confirmed receipts without restoring revoked permissions. Logs expose only approved opaque references. Exercise Personal, Household, Community, Hustle, Sole Trader and Company without profile-derived authority. Module assertion: Report the affected failure domain and separately record where coverage was not observed. A failure in one domain need not label independent domains unhealthy.
