# Ownership

This file owns the control testing module surface contract for Compliance `control_testing`. The planned target `src/control_testing/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 906.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `control_test.rs`, `control_test_criteria.rs`, `control_test_execution.rs`, `control_test_methodology.rs`, `control_test_period.rs`, `control_test_plan.rs`, `control_test_result.rs`, `control_test_scope.rs`, `evaluation/`, `methods/`, `sampling/`. Importing them does not activate policy or perform an external action.

The facade preserves distinct test method, sample coverage and independently supplied results.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
control testing module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible control testing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A test method is known and a sample has zero observed rows; return missing coverage and no passing result.

Apply [L](../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
