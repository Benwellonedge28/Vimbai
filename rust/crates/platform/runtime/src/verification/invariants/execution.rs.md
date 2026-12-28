<!-- Execution; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution contract for Runtime `verification/invariants`. The pinned owner design declares `src/verification/invariants/execution.rs` at line 1335.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Qualification requires exact synthetic observed owner result and stable revision, not descriptor alone. Verify queue acknowledgment cannot become durable outcome. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Isolated Runtime fixture outputs
   ↓
Execution
   ↓
Invariant readiness checks
~~~

# Scalability

No semantic limit is imposed on eligible verification/invariants work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by pinned fixture seed, scenario revision and stable operation order. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use owned isolated inert fixtures and bounded shutdown; do not interact with unapproved real services.

# Errors

Use typed NotRun / Blocked / InvariantViolation / FixtureInvalid outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `fixture_ref`, `scope`, `operation_id`, `expected`, `observed`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Conformance and fault fixtures (NotRun).** Compare independently qualified source, recovery, and final exact operation IDs under serial and concurrent owned synthetic fixtures. Inject cancellation, quota exhaustion, stale authorization and scope mismatch. Verify actual changed-input tests separately from baseline reports; structural documentation verification cannot promote design to runtime pass. Isolated module check: Run two local controls, one with witnessed completion and one only submitted; the latter remains an incomplete verification result.
