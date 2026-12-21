# Ownership

This file owns the approvals / lifecycle module surface contract for Workflow `approvals/lifecycle`. The planned target `src/approvals/lifecycle/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 959.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `abstain.rs`, `approve.rs`, `finalise.rs`, `invalidate.rs`, `reject.rs`, `request.rs`, `review.rs`, `withdraw.rs`. Importing a module is inert and gives no execution authority.

An approved decision is bound to the reviewed edition and is not inherited by revised work.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
approvals / lifecycle module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible approvals / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approve revision 4 of a stationery request, then replace its item list in revision 5. Revision 4 remains historically approved while revision 5 requires new review.

Original acceptance context: Apply [C](../../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
