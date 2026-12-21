# Ownership

This file owns the queue delay contract for Automation `metrics`. The planned target `src/metrics/queue_delay.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1942.

Exact repository placement verified against pinned master line 1942; planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Qualify queue delay with approved clock/calendar and stable occurrence ID. Scheduling is intent, not consent, admission or downstream effect.

Reconciliation rule: Queue-delay measurement pairs supplied enqueue and first qualified claim observations for the same occurrence; a missing claim yields pending rather than zero.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
queue delay
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible queue delay work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert item with enqueue 20 and claim 27 gives a seven-unit wait; a second item with enqueue 20 but no claim remains unmeasured, including when display labels match.

Apply [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
