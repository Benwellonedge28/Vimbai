# Ownership

This file owns the step handler contract for Automation `handler`. The planned target `src/handler/step_handler.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1095.

Exact repository placement verified against [pinned master](../../AUTOMATION-DESIGN.md) line 1095 for `rust/crates/domains/automation/src/handler/step_handler.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. For step handler, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

Reconciliation rule: The interface descriptor separates input/output schema revisions, request reference and returned evidence kind from actual handler invocation. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
step handler
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible step handler work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare two hypothetical handler profiles with same request schema but distinct receipt schema; preserve both and do not assert interchangeability.

Case trace: [n](../../AUTOMATION-ACCEPTANCE-163.md#n).

Apply [N](../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
