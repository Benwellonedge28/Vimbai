<!-- Legacy Metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy metrics contract for Automation `engine/legacy`. The planned target `src/engine/legacy/legacy_metrics.rs` is declared in its pinned owner design, line 1225.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Preserve original legacy metrics and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

# Integration

~~~text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
Legacy Metrics
   ↓
observed step execution and independent owner outcome
~~~

# Scalability

No semantic limit is imposed on eligible legacy metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An inert fixture reports successful schedule admission, but owner application is not independently evidenced. Show attempted not applied, no financial effect and no automatic retry using a new ID. In the legacy metrics projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
