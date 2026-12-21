# Ownership

This file owns the credit management / decisions module surface contract for Receivables `credit_management/decisions`. The planned target `src/credit_management/decisions/mod.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 736.


Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 736; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Expose declared child interfaces: `credit_decision.rs`, `credit_eligibility.rs`, `credit_exception.rs`, `credit_request.rs`, `decision_evidence.rs`, `risk_assessment_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Credit decision summary preserves requested and reviewed exact amounts with separate evidence states.

# Integration

```text
qualified contract terms and reviewed source observations
   ↓
credit management / decisions module surface
   ↓
bounded exposure and terms review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible credit management / decisions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture request C1 USD100 and review proposal USD80 unresolved; display both and no confirmed decision.

Apply [D](../../../RECEIVABLES-ACCEPTANCE-158.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
