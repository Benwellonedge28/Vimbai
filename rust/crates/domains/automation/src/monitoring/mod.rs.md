# Ownership

This file owns the monitoring module surface contract for Automation `monitoring`. The planned target `src/monitoring/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1921.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `attempt_metrics.rs`, `automation_health.rs`, `completion_latency.rs`, `execution_health.rs`, `execution_metrics.rs`, `failure_rate.rs`, `logical_run_metrics.rs`, `metric_definition.rs`, `missed_occurrence.rs`, `monitoring_snapshot.rs`, `overdue_approval.rs`, `queue_delay.rs`, `queue_health.rs`, `reconciliation_metrics.rs`, `resource_metrics.rs`, `retry_metrics.rs`, `scheduler_health.rs`, `scheduling_delay.rs`, `stalled_execution.rs`, `success_rate.rs`, `unresolved_outcome.rs`, `worker_health.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
monitoring module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible monitoring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1921) declares this planned module, not an active implementation. Extend [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) using isolated synthetic fixtures only.

Track an attempted run and one legacy Complete record without receipt. Neither produces an applied counter; incomplete monitoring coverage is explicit.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
