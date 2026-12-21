# Ownership

This file owns the approvals / controls module surface contract for Workflow `approvals/controls`. The planned target `src/approvals/controls/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 949.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:949](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L949).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `approval_authority_binding.rs`, `approval_expiry.rs`, `conflict_of_interest_binding.rs`, `independent_review_binding.rs`, `maker_checker_binding.rs`, `monetary_threshold_binding.rs`, `segregation_of_duties_binding.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_authority_binding.rs, approval_expiry.rs, conflict_of_interest_binding.rs, independent_review_binding.rs, maker_checker_binding.rs, monetary_threshold_binding.rs, segregation_of_duties_binding.rs. Review-control catalogue differentiates declared maker/checker references and historical review evidence from effective approval. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_authority_binding.rs.md`, `approval_expiry.rs.md`, `conflict_of_interest_binding.rs.md`, `independent_review_binding.rs.md`, `maker_checker_binding.rs.md`, `monetary_threshold_binding.rs.md`, `segregation_of_duties_binding.rs.md`.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
approvals / controls module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible approvals / controls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock reviewer evidence references same as maker or missing checker; incomplete independence evidence, no decision performed.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
