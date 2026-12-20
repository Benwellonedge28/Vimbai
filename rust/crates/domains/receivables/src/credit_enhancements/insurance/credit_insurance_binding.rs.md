<!-- Credit Insurance Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit insurance binding contract for Receivables `credit_enhancements/insurance`. The pinned owner design declares `src/credit_enhancements/insurance/credit_insurance_binding.rs` at line 1632.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Carry credit insurance binding with the exact named credit enhancements / insurance record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified contract terms and reviewed source observations
   ↓
Credit Insurance Binding evidence boundary
   ↓
bounded exposure and terms review
~~~

# Scalability

No semantic limit is imposed on eligible credit insurance binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1. At the credit insurance binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry credit insurance binding with the exact named credit enhancements / insurance record, original scope and owner status. Compare the independent source result, not an inferred write.
