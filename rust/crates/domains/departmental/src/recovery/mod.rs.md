<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `interrupted_allocation_request.rs`, `interrupted_department_creation.rs`, `interrupted_hierarchy_change.rs`, `interrupted_internal_charge.rs`, `interrupted_management_assignment.rs`, `interrupted_resource_transfer.rs`, `interrupted_restructuring.rs`, `interrupted_service_operation.rs`, `missing_authority_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unknown_operation_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 3158.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`compensation_request`, `interrupted_allocation_request`, `interrupted_department_creation`, `interrupted_hierarchy_change`, `interrupted_internal_charge`, `interrupted_management_assignment`, `interrupted_resource_transfer`, `interrupted_restructuring`, `interrupted_service_operation`, `missing_authority_receipt`, `orphaned_operation`, `projection_rebuild`, `reconciliation_recovery`, `recovery_verification`, `replay_validation`, `unknown_operation_outcome`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `interrupted_allocation_request.rs`, `interrupted_department_creation.rs`, `interrupted_hierarchy_change.rs`, `interrupted_internal_charge.rs`, `interrupted_management_assignment.rs`, `interrupted_resource_transfer.rs`, `interrupted_restructuring.rs`, `interrupted_service_operation.rs`, `missing_authority_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unknown_operation_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Durable operation log and owner receipts
   ↓
Src Recovery interface composition
   ↓
Recovery coordinator
~~~

# Scalability

No semantic limit is imposed on valid recovery records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `original_intent_ref`, `last_durable_state`, `owner_receipt_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. For this module, compare closure over `interrupted_allocation_request.rs`, `interrupted_department_creation.rs`, `interrupted_hierarchy_change.rs`, `interrupted_internal_charge.rs`, `interrupted_management_assignment.rs`, `interrupted_resource_transfer.rs`, `interrupted_restructuring.rs`, `interrupted_service_operation.rs`, `missing_authority_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unknown_operation_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
