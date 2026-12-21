# Ownership

This file owns the unauthorised action verification fixture for Automation `tests/security`. The planned target `tests/security/unauthorised_action.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 3029.


Exact planned placement: [pinned master](../../AUTOMATION-DESIGN.md) at source line 3029; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Use inert local fixtures strictly, no live targets, exploit development, network actions, financial operations or actual messages. Verify expected states and absence of side effects; no successful baseline can qualify unexercised adapters. Declare inert authorized fixtures and exact expected outcomes for unauthorised action; no external calls or production effects. An unavailable owner is NotRun, not passed.

Reconciliation rule: An unapproved administrative proposal remains a request and must not be displayed as an accepted action.

# Integration

```text
synthetic scoped fixtures and deliberately inert adapters
   ↓
unauthorised action
   ↓
independent test and resource evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible unauthorised action work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `NotRun`, `AssertionFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `RunScope`, `DefinitionEdition`, `ExpectedOwnerReceipt`, `SnapshotId`, `ResourceBudget`, `TestOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Use fictional office record correction C1 with owner decision denied; show denial and preserve original record.

Apply [R](../../AUTOMATION-ACCEPTANCE-163.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
