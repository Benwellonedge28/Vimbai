# Ownership

This file owns the interoperability / imports module surface contract for Automation `interoperability/imports`. The planned target `src/interoperability/imports/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 2539.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `legacy_rule_import.rs`, `schedule_import.rs`, `template_import.rs`, `workflow_import.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
interoperability / imports module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible interoperability / imports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify exactly 4 direct owner-local descriptor child names and no others. A synthetic legacy catalogue record is missing source edition while a template descriptor has a qualified edition; preserve both as distinct records without activating imported content. The facade is inert administrative composition; importing it does not trigger any operation.

Apply [Q](../../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
