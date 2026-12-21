<!-- Investment Performance Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the investment performance reference contract for Public Finance `sovereign_funds`. Planned target `src/sovereign_funds/investment_performance_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2087. No Rust crate exists here at this pin. The pinned owner design declares `src/sovereign_funds/investment_performance_reference.rs` at line 2087.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Use the versioned qualified investment performance reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
Treasury and Liabilities authoritative records
   ↓
Investment Performance Reference
   ↓
cash, exposure and funding review
~~~

# Scalability

No semantic limit is imposed on eligible investment performance reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100 available and EUR 100 restricted remain separately scoped amounts; neither sums to 200 available nor permits a draw. A guarantee trigger remains exposure until the owner qualifies actual liability. File-specific assertion: Do not initiate payment, borrowing or transfers. Use synthetic typed records only; verify no owner mutation is inferred from this result.
