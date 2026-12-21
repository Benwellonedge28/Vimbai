# Ownership

This file owns the risk escalation binding contract for Receivables `fraud_evidence`. The planned target `src/fraud_evidence/risk_escalation_binding.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2442.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2442 for `rust/crates/domains/receivables/src/fraud_evidence/risk_escalation_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Keep risk escalation binding documented as verified observation or advisory exposure with method, uncertainty and cutoff. It does not place trades or move funds.

Reconciliation rule: Reported risk-referral record retains referral and case identifiers separate from any actual dispatch or follow-up decision.

# Integration

```text
authorized policy and qualified source evidence
   ↓
risk escalation binding
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible risk escalation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic S1 includes opaque referral reference R1; S2 is unlinked and pending; reader preserves both and sends no referral.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
