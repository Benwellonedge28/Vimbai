# Ownership

This file owns the governance module surface contract for Workflow `governance`. The planned target `src/governance/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2693.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `change_impact.rs`, `change_request.rs`, `definition_ownership.rs`, `definition_revocation.rs`, `definition_stewardship.rs`, `emergency_change.rs`, `governance_context.rs`, `governance_evidence.rs`, `governance_history.rs`, `independent_review_binding.rs`, `publication_approval.rs`. Importing a module is inert and gives no execution authority.

Governance records preserve the supplied policy edition and distinct reviewed evidence reference without adopting approval or execution status.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
governance module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible governance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A review record cites edition 1 while edition 2 is published; history retains edition 1 and no new review conclusion is inferred.

Apply [C](../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
