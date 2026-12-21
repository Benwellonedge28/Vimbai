<!-- Receivables penalty calculation binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the penalty calculation binding contract for Receivables `charges/penalties`. The planned target `src/charges/penalties/penalty_calculation_binding.rs` appears in the pinned master at source line 1547.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Carry penalty calculation binding with the exact named charges / penalties record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified contract terms and reviewed source observations
   ↓
Receivables penalty calculation binding contract
   ↓
bounded exposure and terms review
~~~

# Scalability

No semantic limit is imposed on eligible penalty calculation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1. Verify the penalty calculation binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
