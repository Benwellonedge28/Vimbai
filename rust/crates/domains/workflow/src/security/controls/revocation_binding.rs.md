# Ownership

This file owns the revocation binding contract for Workflow `security/controls`. The planned target `src/security/controls/revocation_binding.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2029.


Exact planned placement: [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2029; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Carry revocation binding as an explicit security / controls record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Previously supplied review decision metadata remains historical when the responsible owner separately reports its revocation.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
revocation binding
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible revocation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Read fictional approval reference A1 and revoked-status record R1; display A1 as historical and current approval unavailable.

Apply [C](../../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
