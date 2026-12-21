<!-- Credit terms / discount calculation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the discount calculation binding contract for Receivables `credit_terms/discounts`. The planned target `src/credit_terms/discounts/discount_calculation_binding.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 689.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Carry discount calculation binding with the exact named credit terms / discounts record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified contract terms and reviewed source observations
   ↓
Credit terms / discount calculation binding
   ↓
bounded exposure and terms review
~~~

# Scalability

No semantic limit is imposed on eligible discount calculation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry discount calculation binding with the exact named credit terms / discounts record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Replace only the quoted or rule edition and keep the reported amount equal; the new approval cannot be inherited and past issued amounts remain unchanged.
