<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `alternative_plan.rs`, `carrier_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `facility_failure.rs`, `failure_classification.rs`, `incomplete_handover.rs`, `isolation.rs`, `missed_connection.rs`, `network_disruption.rs`, `partial_delivery.rs`, `power_interruption.rs`, `retry_eligibility.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 2786.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Expose the mapped child interfaces: `alternative_plan.rs`, `carrier_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `facility_failure.rs`, `failure_classification.rs`, `incomplete_handover.rs`, `isolation.rs`, `missed_connection.rs`, `network_disruption.rs`, `partial_delivery.rs`, `power_interruption.rs`, `retry_eligibility.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Keep the previously verified interfaces `alternative_plan.rs`, `carrier_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `facility_failure.rs`, `failure_classification.rs`, `incomplete_handover.rs`, `isolation.rs`, `missed_connection.rs`, `network_disruption.rs`, `partial_delivery.rs`, `power_interruption.rs`, `retry_eligibility.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Src Resilience composition boundary
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. Exercise the composition with the verified neighboring interfaces `alternative_plan.rs`, `carrier_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `facility_failure.rs`, `failure_classification.rs`, `incomplete_handover.rs`, `isolation.rs`, `missed_connection.rs`, `network_disruption.rs`, `partial_delivery.rs`, `power_interruption.rs`, `retry_eligibility.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
