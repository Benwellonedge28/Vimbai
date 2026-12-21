# Ownership

This file owns the accounting integration module surface contract for Automation `accounting_integration`. The planned target `src/accounting_integration/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2002.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 2002; design only, not implementation or execution evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `accounting_action_reference.rs`, `accounting_event_reference.rs`, `accounting_failure.rs`, `accounting_receipt.rs`, `accrual_request.rs`, `adjustment_request.rs`, `depreciation_request.rs`, `period_operation_request.rs`, `reconciliation_request.rs`, `recurring_journal_request.rs`, `statement_refresh_request.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The facade keeps proposal metadata, independently observed accounting receipts, and reported failures separate across child contracts. Exact direct child contracts: `accounting_action_reference.rs`, `accounting_event_reference.rs`, `accounting_failure.rs`, `accounting_receipt.rs`, `accrual_request.rs`, `adjustment_request.rs`, `depreciation_request.rs`, `period_operation_request.rs`, `reconciliation_request.rs`, `recurring_journal_request.rs`, `statement_refresh_request.rs`.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
accounting integration module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible accounting integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic request Q1 and accounting receipt R2 reference different operations; retain Q1 pending, R2 provenance unchanged.

Apply [N](../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
