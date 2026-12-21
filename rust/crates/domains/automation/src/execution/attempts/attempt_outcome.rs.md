# Ownership

This file owns the attempt outcome contract for Automation `execution/attempts`. The planned target `src/execution/attempts/attempt_outcome.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1274.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 1274 for `rust/crates/domains/automation/src/execution/attempts/attempt_outcome.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Record exact meaning and original owner of attempt outcome; plans, delivery acknowledgments and durable owner results are not interchangeable.

Reconciliation rule: An attempt outcome record identifies the attempt and observed result kind; no inferred result from presence of start evidence. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
attempt outcome
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible attempt outcome work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Attempt A1 has no outcome and A2 has explicit failure. Preserve distinction and no success claim for either.

Case trace: [n](../../../AUTOMATION-ACCEPTANCE-163.md#n).

Apply [N](../../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
