# Ownership

This file owns the approvals module surface contract for Receivables `approvals`. The planned target `src/approvals/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2354.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2354 for `rust/crates/domains/receivables/src/approvals/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `approval_context.rs`, `approval_evidence.rs`, `approval_requirement_binding.rs`, `approval_version_binding.rs`, `assignment_approval.rs`, `credit_exception_approval.rs`, `credit_limit_approval.rs`, `credit_note_approval.rs`, `impairment_approval.rs`, `netting_approval.rs`, `payment_arrangement_approval.rs`, `receivable_adjustment_approval.rs`, `recovery_adjustment_approval.rs`, `refund_approval.rs`, `restructuring_approval.rs`, `write_off_approval.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: approval surface exposes recorded decision identity, target revision and coverage without deriving grant or changing approval; direct owner interfaces are exactly approval_context.rs, approval_requirement_binding.rs, credit_limit_approval.rs, credit_exception_approval.rs, receivable_adjustment_approval.rs, credit_note_approval.rs, refund_approval.rs, payment_arrangement_approval.rs, restructuring_approval.rs, impairment_approval.rs, write_off_approval.rs, recovery_adjustment_approval.rs, assignment_approval.rs, netting_approval.rs, approval_version_binding.rs, approval_evidence.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `approval_context.rs.md`, `approval_evidence.rs.md`, `approval_requirement_binding.rs.md`, `approval_version_binding.rs.md`, `assignment_approval.rs.md`, `credit_exception_approval.rs.md`, `credit_limit_approval.rs.md`, `credit_note_approval.rs.md`, `impairment_approval.rs.md`, `netting_approval.rs.md`, `payment_arrangement_approval.rs.md`, `receivable_adjustment_approval.rs.md`, `recovery_adjustment_approval.rs.md`, `refund_approval.rs.md`, `restructuring_approval.rs.md`, `write_off_approval.rs.md`.

# Integration

```text
authorized policy and qualified source evidence
   ↓
approvals module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible approvals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two records refer to equal amounts but distinct revision IDs; reader retains the two recorded statuses without substituting one for another or mutating the item.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
