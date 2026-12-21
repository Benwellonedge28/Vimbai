# Ownership

This file owns the participant privacy contract for Workflow `privacy`. The planned target `src/privacy/participant_privacy.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2055.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2055](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2055).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Qualify participant privacy against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

**File-specific invariant:** Participant privacy descriptor preserves anonymous participant-record reference and classification label only, no actual person data or permission change. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
participant privacy
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible participant privacy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Mock P1/v1 classified confidential and P1/v2 unknown. Preserve category version and no identities or content displayed.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.
