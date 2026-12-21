# Ownership

This file owns the inconsistent impairment assessment contract for Receivables `fraud_evidence`. The planned target `src/fraud_evidence/inconsistent_impairment_assessment.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2440.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2440 for `rust/crates/domains/receivables/src/fraud_evidence/inconsistent_impairment_assessment.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Carry inconsistent impairment assessment with the exact named fraud evidence record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Reconciliation rule: Assessment review descriptor retains two original assessment edition references and supplied uncertainty, independent from values and Accounting effect.

# Integration

```text
authorized policy and qualified source evidence
   ↓
inconsistent impairment assessment
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible inconsistent impairment assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two simulated impairment assessments have same amount but different source editions; review retains both and supplied pending status with no new assessment or posting.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
