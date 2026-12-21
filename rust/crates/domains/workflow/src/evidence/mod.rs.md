# Ownership

This file owns the evidence module surface contract for Workflow `evidence`. The planned target `src/evidence/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2586.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 2570; design only, not implementation or execution evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Approval applies to exact action, input revision, scope, purpose and deadline. Recheck at effect. Do not use stale delegation, broad credentials or unverifiable evidence; omit protected metadata on deny and retain independent duties. Expose mapped local interfaces: `action_receipt_verification.rs`, `approval_evidence.rs`, `approval_verification.rs`, `assignment_evidence.rs`, `authorisation_evidence.rs`, `cancellation_evidence.rs`, `compensation_evidence.rs`, `compensation_verification.rs`, `decision_evidence.rs`, `definition_evidence.rs`, `definition_version_verification.rs`, `evidence_manifest.rs`, `execution_evidence.rs`, `ledger_receipt_verification.rs`, `migration_evidence.rs`, `participant_evidence.rs`, `process_trace_verification.rs`, `task_receipt_verification.rs`, `transition_evidence.rs`, `transition_reproduction.rs`, `verification_context.rs`, `verification_receipt.rs`, `workflow_evidence.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Evidence facade keeps original evidence references and supplied result observations separate. Exact direct child contracts: `approval_evidence.rs`, `assignment_evidence.rs`, `authorisation_evidence.rs`, `cancellation_evidence.rs`, `compensation_evidence.rs`, `decision_evidence.rs`, `definition_evidence.rs`, `evidence_manifest.rs`, `execution_evidence.rs`, `migration_evidence.rs`, `participant_evidence.rs`, `transition_evidence.rs`, `workflow_evidence.rs`.

# Integration

```text
current scoped identity, approved policy and evidence
   ↓
evidence module surface
   ↓
human-reviewed admission and disclosure
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `ApprovalStale`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParticipantRef`, `Scope`, `AuthorityRef`, `DelegationRef`, `PolicyEdition`, `StepRevision`, `ApprovalReceipt`, `EvidenceCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two reports share digest label but different original IDs; display distinct evidence references, no combined proof.

Apply [C](../../WORKFLOW-ACCEPTANCE-163.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
