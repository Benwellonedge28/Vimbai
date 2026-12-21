# Ownership

This file owns the intelligence integration module surface contract for Automation `intelligence_integration`. The planned target `src/intelligence_integration/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2119.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2119](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2119).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `anomaly_trigger.rs`, `approved_execution_request.rs`, `human_confirmation.rs`, `intelligence_evidence.rs`, `intelligence_signal_reference.rs`, `recommendation_explanation.rs`, `recommendation_reference.rs`, `suggested_rule.rs`, `workflow_recommendation.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly anomaly_trigger.rs, approved_execution_request.rs, human_confirmation.rs, intelligence_evidence.rs, intelligence_signal_reference.rs, recommendation_explanation.rs, recommendation_reference.rs, suggested_rule.rs, workflow_recommendation.rs. Hypothetical recommendation, declared signal and reviewed request metadata do not invoke intelligence, inspect people or produce actions. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `anomaly_trigger.rs.md`, `approved_execution_request.rs.md`, `human_confirmation.rs.md`, `intelligence_evidence.rs.md`, `intelligence_signal_reference.rs.md`, `recommendation_explanation.rs.md`, `recommendation_reference.rs.md`, `suggested_rule.rs.md`, `workflow_recommendation.rs.md`.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
intelligence integration module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible intelligence integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Recommendation H1 predicted label and no owner outcome; keep prediction separate from real evidence.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
