<!-- Ledger integration / ledger reconciliation request; planned design only, no implementation claimed. -->

# Ownership

This file owns the ledger reconciliation request contract for Automation `ledger_integration`. The planned target `src/ledger_integration/ledger_reconciliation_request.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2056.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Carry ledger reconciliation request as an explicit ledger integration record within approved scope, keeping planned, acknowledged and independently applied states separate. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
Ledger integration / ledger reconciliation request
   ↓
observed step execution and independent owner outcome
~~~

# Scalability

No semantic limit is imposed on eligible ledger reconciliation request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/ledger_integration/ledger_reconciliation_request.rs, use an isolated fixture for this contract: Carry ledger reconciliation request as an explicit ledger integration record within approved scope, keeping planned, acknowledged and independently applied states separate. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
