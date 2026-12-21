# Ownership

This file owns the policies / execution module surface contract for Workflow `policies/execution`. The planned target `src/policies/execution/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2662.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2662](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2662).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `cancellation_policy.rs`, `compensation_policy.rs`, `execution_policy.rs`, `retry_policy.rs`, `timeout_policy.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly cancellation_policy.rs, compensation_policy.rs, execution_policy.rs, retry_policy.rs, timeout_policy.rs. Declared execution policy profile and historical observation categories remain independent of actual scheduling or decisions. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `cancellation_policy.rs.md`, `compensation_policy.rs.md`, `execution_policy.rs.md`, `retry_policy.rs.md`, `timeout_policy.rs.md`.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
policies / execution module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible policies / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** P1/v1 and v2 distinct policy labels, no current evidence, no run.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
