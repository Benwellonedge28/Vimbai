# Ownership

This file owns the legacy handler adapter contract for Automation `compatibility`. The planned target `src/compatibility/legacy_handler_adapter.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2652.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2652](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2652).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. For legacy handler adapter, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

**File-specific invariant:** Adapter catalogue metadata keeps old handler reference, source revision and explicit mapping result separate from actual adapter use. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
legacy handler adapter
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible legacy handler adapter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Adapter record A1 points to H1/v1, proposed H1/v2 has no qualified mapping; preserve original reference and unresolved status.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
