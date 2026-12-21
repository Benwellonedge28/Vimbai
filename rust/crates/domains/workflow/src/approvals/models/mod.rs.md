# Ownership

This file owns the approvals / models module surface contract for Workflow `approvals/models`. The planned target `src/approvals/models/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 937.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `conditional_approval.rs`, `majority_approval.rs`, `parallel_approval.rs`, `quorum_approval.rs`, `sequential_approval.rs`, `single_approval.rs`, `supermajority_approval.rs`, `unanimous_approval.rs`, `weighted_approval.rs`. Importing a module is inert and gives no execution authority.

Represent withdrawn approval and pending approval as separate states while preserving the decision revision.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
approvals / models module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible approvals / models module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read two identical administrative purchase reviews, one pending and one withdrawn. Only the pending case appears in the review queue, and neither is reported as approved.

Original acceptance context: Apply [C](../../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
