# Ownership

This file owns the compensation verification contract for Workflow `verification`. The planned target `src/verification/compensation_verification.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2594.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2594](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2594).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Resolve compensation verification using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions.

**File-specific invariant:** Compensation evidence observation references original operation and separate compensation receipt identity; neither erases source history. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
compensation verification
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compensation verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** O1 original evidence R1 and candidate compensation R2 not yet qualified. Retain R1 and unresolved R2.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
