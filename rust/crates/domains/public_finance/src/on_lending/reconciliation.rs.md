# Ownership

This file owns the reconciliation contract for Public Finance `on_lending`. Planned target `src/on_lending/reconciliation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 2230. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Link recorded receivable balance and qualifying disbursement evidence without initiating funds, legal advice, or implying the recipient paid from a forecast.

# Integration

```text
Treasury and Liabilities authoritative records
   ↓
reconciliation
   ↓
cash, exposure and funding review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible reconciliation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic register says opening USD100, planned reduction USD15 and separately confirmed USD10 repayment. Reconcile to USD90 on authoritative evidence, not USD85; pending forecast remains separate.

Original acceptance context: Apply [G](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#g) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
