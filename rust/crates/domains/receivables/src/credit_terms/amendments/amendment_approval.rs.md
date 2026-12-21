<!-- Credit terms / amendment approval; planned design only, no implementation claimed. -->

# Ownership

This file owns the amendment approval contract for Receivables `credit_terms/amendments`. The planned target `src/credit_terms/amendments/amendment_approval.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 696.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Qualify amendment approval against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified contract terms and reviewed source observations
   ↓
Credit terms / amendment approval
   ↓
bounded exposure and terms review
~~~

# Scalability

No semantic limit is imposed on eligible amendment approval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Qualify amendment approval against current grant and approved purpose. The latter must retain prior qualified state and cannot grant authority. Change the reviewed payload revision alone; a stale qualification does not issue, apply, settle or post anything.
