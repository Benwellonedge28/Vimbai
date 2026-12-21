# Ownership

This file owns the checkpoint recovery contract for Automation `benches`. The planned target `benches/checkpoint_recovery.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 3112.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:3112](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L3112).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Use inert local fixtures strictly, no live targets, exploit development, network actions, financial operations or actual messages. Verify expected states and absence of side effects; no successful baseline can qualify unexercised adapters. Declare inert authorized fixtures and exact expected outcomes for checkpoint recovery; no external calls or production effects. An unavailable owner is NotRun, not passed.

**File-specific invariant:** Benchmark the proposed static checkpoint-observation inventory and report performance separately from recovery success. Distinguish candidate marker from confirmed marker. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
synthetic scoped fixtures and deliberately inert adapters
   ↓
checkpoint recovery
   ↓
independent test and resource evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible checkpoint recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `NotRun`, `AssertionFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `RunScope`, `DefinitionEdition`, `ExpectedOwnerReceipt`, `SnapshotId`, `ResourceBudget`, `TestOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R](../AUTOMATION-ACCEPTANCE-163.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic checkpoints C1 confirmed and C2 incomplete. At each fixture size, count both kinds and label checkpoint C2 unresolved; no recovery activity or result claim.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#r`. This is design qualification only; execution and owner acceptance remain NotRun.
