# Ownership

This file owns the handler / legacy module surface contract for Automation `handler/legacy`. The planned target `src/handler/legacy/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1109.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 1109 for `rust/crates/domains/automation/src/handler/legacy/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `compatibility_adapter.rs`, `legacy_step_handler.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: compatibility_adapter.rs, legacy_step_handler.rs. Keep original handler profile and explicit compatibility reference separate. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `compatibility_adapter.rs.md`, `legacy_step_handler.rs.md`.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
handler / legacy module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible handler / legacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Enumerate exactly legacy_step_handler and compatibility_adapter. A synthetic profile without mapping remains unresolved rather than substitute a handler.

Case trace: [n](../../../AUTOMATION-ACCEPTANCE-163.md#n).

Apply [N](../../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
