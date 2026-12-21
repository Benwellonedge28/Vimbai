# Ownership

This file owns the policies / credit module surface contract for Receivables `policies/credit`. The planned target `src/policies/credit/mod.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 2716.


Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 2716; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `credit_exception_policy.rs`, `credit_hold_policy.rs`, `credit_limit_policy.rs`, `credit_terms_policy.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Credit policy facade preserves effective edition and proposal status separately for terms and limits.

# Integration

```text
authorized policy and qualified source evidence
   ↓
policies / credit module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible policies / credit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture terms edition 2 effective and limit edition 3 proposed; list each independent status without applying proposed limit.

Apply [H](../../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
