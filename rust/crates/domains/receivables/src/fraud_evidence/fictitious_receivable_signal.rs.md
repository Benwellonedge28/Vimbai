# Ownership

This file owns the fictitious receivable signal contract for Receivables `fraud_evidence`. The planned target `src/fraud_evidence/fictitious_receivable_signal.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2429.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2429 for `rust/crates/domains/receivables/src/fraud_evidence/fictitious_receivable_signal.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Carry fictitious receivable signal with the exact named fraud evidence record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Reconciliation rule: Reported receivable review category is separate from original receivable identity and independently supplied review outcome, no determination of validity.

# Integration

```text
authorized policy and qualified source evidence
   ↓
fictitious receivable signal
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fictitious receivable signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic open item I1 and review X1 with unresolved status remain linked; an item with same nickname I2 stays separate; neither item is deleted or altered.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
