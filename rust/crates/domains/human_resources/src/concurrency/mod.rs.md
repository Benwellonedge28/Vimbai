<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `aggregate_revision.rs`, `attendance_event_claim.rs`, `benefit_enrolment_claim.rs`, `compensation_revision_claim.rs`, `conflict_detection.rs`, `employee_identity_claim.rs`, `employee_number_claim.rs`, `employment_identity_claim.rs`, `leave_entitlement_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `position_occupancy_claim.rs`, `roster_assignment_claim.rs`, `separation_operation_claim.rs`, `verification.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 3267.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `aggregate_revision.rs`, `attendance_event_claim.rs`, `benefit_enrolment_claim.rs`, `compensation_revision_claim.rs`, `conflict_detection.rs`, `employee_identity_claim.rs`, `employee_number_claim.rs`, `employment_identity_claim.rs`, `leave_entitlement_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `position_occupancy_claim.rs`, `roster_assignment_claim.rs`, `separation_operation_claim.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect. Keep the previously verified interfaces `aggregate_revision.rs`, `attendance_event_claim.rs`, `benefit_enrolment_claim.rs`, `compensation_revision_claim.rs`, `conflict_detection.rs`, `employee_identity_claim.rs`, `employee_number_claim.rs`, `employment_identity_claim.rs`, `leave_entitlement_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `position_occupancy_claim.rs`, `roster_assignment_claim.rs`, `separation_operation_claim.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped employment operation and qualified source events
   ↓
Src Concurrency composition boundary
   ↓
durable HR record and authorized projection
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official. Exercise the composition with the verified neighboring interfaces `aggregate_revision.rs`, `attendance_event_claim.rs`, `benefit_enrolment_claim.rs`, `compensation_revision_claim.rs`, `conflict_detection.rs`, `employee_identity_claim.rs`, `employee_number_claim.rs`, `employment_identity_claim.rs`, `leave_entitlement_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `position_occupancy_claim.rs`, `roster_assignment_claim.rs`, `separation_operation_claim.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
