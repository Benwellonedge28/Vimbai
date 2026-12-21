<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `storage_failure_reference.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 3140.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose the declared sibling contracts (`connectivity_failure`, `continuity`, `degraded_operation`, `failure_classification`, `failure_isolation`, `incomplete_financial_evidence`, `interrupted_operation`, `power_interruption`, `retry_eligibility`, `storage_failure_reference`, `unavailable_authority`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep the previously verified interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `storage_failure_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Runtime availability and durable checkpoints
   ↓
Src Resilience composition boundary
   ↓
Departmental degradation coordinator
~~~

# Scalability

No semantic limit is imposed on valid resilience records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `capability_state`, `checkpoint`, `owner_availability`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. Exercise the composition with the verified neighboring interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `failure_isolation.rs`, `incomplete_financial_evidence.rs`, `interrupted_operation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `storage_failure_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
