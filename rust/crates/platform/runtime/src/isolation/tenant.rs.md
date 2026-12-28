<!-- Tenant; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant contract for Runtime `isolation`. Planned Rust target `src/isolation/tenant.rs`. See pinned design at source line 663. This contract does not claim the target is already implemented. The pinned owner design declares `src/isolation/tenant.rs` at line 772.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Require verified active scoped authority and no name-based joining. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized workload/tenant scopes
   ↓
Tenant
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

**Proposed; NotRun.** Fixture expected outcome: Under fixture Book A authorize labeled task X using Security decision 5. Book B has the same label X but different ID and scope; deny reuse. When decision 6 revokes entry, disable new claims and preserve already confirmed receipts without restoring revoked permissions. Logs expose only approved opaque references. Exercise Personal, Household, Community, Hustle, Sole Trader and Company without profile-derived authority. Module assertion: Two tenants with equal names have distinct inventories, operation IDs and queued counts; aggregate observation cannot make either scope substitute for the other.
