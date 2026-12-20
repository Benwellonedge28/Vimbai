<!-- Public_Finance treasury single account reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the treasury single account reference contract for Public Finance `treasury_coordination`. Planned target `src/treasury_coordination/treasury_single_account_reference.rs` appears in the pinned master at source line 2139. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Use the versioned qualified treasury single account reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
Treasury and Liabilities authoritative records
   ↓
Public_Finance treasury single account reference contract
   ↓
cash, exposure and funding review
~~~

# Scalability

No semantic limit is imposed on eligible treasury single account reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 100 available and EUR 100 restricted remain separately scoped amounts; neither sums to 200 available nor permits a draw. A guarantee trigger remains exposure until the owner qualifies actual liability. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Reuse the display label of treasury single account reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
