# Ownership

This file owns the rule engine / execution module surface contract for Compliance `rule_engine/execution`. The planned target `src/rule_engine/execution/mod.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 723.

Exact owning design pin: [rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:723](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L723).

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `conflict_detection.rs`, `dependency_resolution.rs`, `deterministic_execution.rs`, `execution_trace.rs`, `incremental_evaluation.rs`, `rule_evaluation.rs`, `rule_priority.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** The execution facade only exposes the exact owner-master children (rule_evaluation, dependency_resolution, rule_priority, conflict_detection, deterministic_execution, incremental_evaluation, execution_trace); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `conflict_detection.rs.md`, `dependency_resolution.rs.md`, `deterministic_execution.rs.md`, `execution_trace.rs.md`, `incremental_evaluation.rs.md`, `rule_evaluation.rs.md`, `rule_priority.rs.md`.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
rule engine / execution module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible rule engine / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L](../../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated execution contract fixture, enumerate exactly 7 direct child contracts (rule_evaluation, dependency_resolution, rule_priority, conflict_detection, deterministic_execution, incremental_evaluation, execution_trace); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
