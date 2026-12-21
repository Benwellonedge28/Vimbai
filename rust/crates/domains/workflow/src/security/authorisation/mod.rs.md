# Ownership

This file owns the security / authorisation module surface contract for Workflow `security/authorisation`. The planned target `src/security/authorisation/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2012.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2012](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2012).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `approval_authorisation.rs`, `cancellation_authorisation.rs`, `compensation_authorisation.rs`, `definition_authorisation.rs`, `dispatch_authorisation.rs`, `initiation_authorisation.rs`, `publication_authorisation.rs`, `task_authorisation.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_authorisation.rs, cancellation_authorisation.rs, compensation_authorisation.rs, definition_authorisation.rs, dispatch_authorisation.rs, initiation_authorisation.rs, publication_authorisation.rs, task_authorisation.rs. Opaque review evidence categories remain distinct by original scope, operation and edition; missing evidence refuses qualification, no live decision. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_authorisation.rs.md`, `cancellation_authorisation.rs.md`, `compensation_authorisation.rs.md`, `definition_authorisation.rs.md`, `dispatch_authorisation.rs.md`, `initiation_authorisation.rs.md`, `publication_authorisation.rs.md`, `task_authorisation.rs.md`.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
security / authorisation module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible security / authorisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** A dispatch request v2 has review v1; unqualified, no actual actions.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
