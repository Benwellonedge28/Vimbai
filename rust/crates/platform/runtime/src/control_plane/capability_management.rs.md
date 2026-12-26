<!-- Capability management; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability management contract for Runtime `control_plane`. The pinned owner design declares `src/control_plane/capability_management.rs` at line 1175.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Capability metadata keeps installed, declared and actually observed runtime readiness distinct. Separate requested, applied and independently available capabilities. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized runtime operator intents
   ↓
Capability management
   ↓
Runtime administrative views and commands
~~~

# Scalability

No semantic limit is imposed on eligible control plane work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by authorized scope, operation identity and owner decision version. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep private fields, secrets and broader credentials outside queues/logs; require current authority before effect and on resume.

# Errors

Use typed AuthorityDenied / AuthorityRevoked / ScopeMismatch / EvidenceMissing outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `command_ref`, `instance_ref`, `scope`, `policy_rev`, `observed_state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Scope, secrecy and revocation (NotRun).** Under fixture Book A authorize labeled task X using Security decision 5. Book B has the same label X but different ID and scope; deny reuse. When decision 6 revokes entry, disable new claims and preserve already confirmed receipts without restoring revoked permissions. Logs expose only approved opaque references. Exercise Personal, Household, Community, Hustle, Sole Trader and Company without profile-derived authority. Isolated module check: A sterile fake lists a disabled scheduling capability that is installed; display installed and disabled without claiming worker admission.
