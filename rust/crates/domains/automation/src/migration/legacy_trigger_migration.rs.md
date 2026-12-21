# Ownership

This file owns the legacy trigger migration contract for Automation `migration`. The planned target `src/migration/legacy_trigger_migration.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2606.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Qualify legacy trigger migration with approved clock/calendar and stable occurrence ID. Scheduling is intent, not consent, admission or downstream effect.

Unrecognised legacy trigger descriptions are retained only as inert historical metadata.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
legacy trigger migration
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible legacy trigger migration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Imported trigger record T references unknown type; migration list reports unresolved T with no planned occurrence.

Apply [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
