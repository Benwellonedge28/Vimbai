# Ownership

This file owns the group assignment contract for Workflow `assignments`. The planned target `src/assignments/group_assignment.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 907.

Exact repository placement verified against [pinned master](../../WORKFLOW-DESIGN.md) line 907 for `rust/crates/domains/workflow/src/assignments/group_assignment.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Carry group assignment as an explicit assignments record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Group assignment record preserves group reference and exact task identity without expanding members or implying individual acceptance. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
group assignment
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible group assignment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Task T1 cites G1 and no individual assignment; report group reference only, no fabricated person records.

Case trace: [c](../../WORKFLOW-ACCEPTANCE-163.md#c).

Apply [C](../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
