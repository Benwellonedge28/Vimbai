# Ownership

This file owns the execution attempt contract for Automation `execution/attempts`. The planned target `src/execution/attempts/execution_attempt.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1270.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 1270 for `rust/crates/domains/automation/src/execution/attempts/execution_attempt.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. For execution attempt, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

Reconciliation rule: The attempt record distinguishes logical run identity, attempt identity and occurrence reference, with absent outcome distinct from verified success. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
execution attempt
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible execution attempt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A1 and A2 belong to run R1 and occurrence O1, but have distinct identities; both remain in record list.

Case trace: [n](../../../AUTOMATION-ACCEPTANCE-163.md#n).

Apply [N](../../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
