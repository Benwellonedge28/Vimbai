# Ownership

This file owns the approvals module surface contract for Workflow `approvals`. The planned target `src/approvals/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 929.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:929](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L929).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `approval_context.rs`, `approval_decision.rs`, `approval_receipt.rs`, `approval_request.rs`, `approval_requirement.rs`, `controls/`, `lifecycle/`, `models/`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_context.rs, approval_decision.rs, approval_receipt.rs, approval_request.rs, approval_requirement.rs, controls/mod.rs, lifecycle/mod.rs, models/mod.rs. Declared models, request, observed decision and review evidence categories remain independent of actual rights. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_context.rs.md`, `approval_decision.rs.md`, `approval_receipt.rs.md`, `approval_request.rs.md`, `approval_requirement.rs.md`, `controls/mod.rs.md`, `lifecycle/mod.rs.md`, `models/mod.rs.md`.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
approvals module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible approvals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Q1/v2 has historical review evidence v1 only, no current result.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
