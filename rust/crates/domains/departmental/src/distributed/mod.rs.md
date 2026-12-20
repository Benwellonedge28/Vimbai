<!-- Src Distributed interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_assignment.rs`, `coordination_state.rs`, `cross_department_coordination.rs`, `department_partition.rs`, `distributed_resource_reference.rs`, `organisation_partition.rs`, `partial_failure.rs`, `reconciliation.rs`, `regional_partition.rs`, `remote_department_reference.rs`. The pinned owner design declares `src/distributed/mod.rs` at line 3079.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`authority_assignment`, `coordination_state`, `cross_department_coordination`, `department_partition`, `distributed_resource_reference`, `organisation_partition`, `partial_failure`, `reconciliation`, `regional_partition`, `remote_department_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `authority_assignment.rs`, `coordination_state.rs`, `cross_department_coordination.rs`, `department_partition.rs`, `distributed_resource_reference.rs`, `organisation_partition.rs`, `partial_failure.rs`, `reconciliation.rs`, `regional_partition.rs`, `remote_department_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized department partitions
   ↓
Src Distributed interface composition
   ↓
Coordination and recovery
~~~

# Scalability

No semantic limit is imposed on valid distributed records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `partition_ref`, `scope`, `authority_epoch`, `operation_id`, `outcome_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. For this module, compare closure over `authority_assignment.rs`, `coordination_state.rs`, `cross_department_coordination.rs`, `department_partition.rs`, `distributed_resource_reference.rs`, `organisation_partition.rs`, `partial_failure.rs`, `reconciliation.rs`, `regional_partition.rs`, `remote_department_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
