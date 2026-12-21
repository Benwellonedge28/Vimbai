# Ownership

This file owns the compatibility module surface contract for Automation `compatibility`. The planned target `src/compatibility/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2647.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `action_diagnostic.rs`, `compatibility_report.rs`, `concurrency_diagnostic.rs`, `condition_diagnostic.rs`, `dependency_status.rs`, `deprecation.rs`, `diagnostic.rs`, `diagnostic_code.rs`, `diagnostic_redaction.rs`, `execution_diagnostic.rs`, `legacy_execution_api.rs`, `legacy_handler_adapter.rs`, `legacy_rule_api.rs`, `legacy_schedule_adapter.rs`, `legacy_status_mapping.rs`, `legacy_task_api.rs`, `recovery_diagnostic.rs`, `scheduling_diagnostic.rs`, `schema_compatibility.rs`, `version_negotiation.rs`, `workflow_diagnostic.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
compatibility module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2647) declares this planned module, not an active implementation. Extend [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) using isolated synthetic fixtures only.

Reproduce the legacy Complete string exactly while exposing separate current unqualified status. A matching count cannot upgrade it to applied.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
