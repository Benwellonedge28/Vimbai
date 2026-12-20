<!-- Execution Metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution metrics contract for Automation `monitoring`. The planned target `src/monitoring/execution_metrics.rs` is declared in its pinned owner design, line 1935.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. For execution metrics, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

# Integration

~~~text
qualified read-only metrics, history and typed fixture inputs
   ↓
Execution Metrics
   ↓
inert analyses and cutover decisions
~~~

# Scalability

No semantic limit is imposed on eligible execution metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A legacy run has Complete but no adapter receipt. Preserve its historical label and classify new evidence as unqualified; matching statistics do not make it applied. In the execution metrics projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
