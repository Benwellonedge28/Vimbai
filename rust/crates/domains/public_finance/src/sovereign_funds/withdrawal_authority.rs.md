# Ownership

This file owns the withdrawal authority contract for Public Finance `sovereign_funds`. Planned target `src/sovereign_funds/withdrawal_authority.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2086. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Qualify withdrawal authority against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

A withdrawal authority observation cannot be substituted for cash availability or independently evidenced execution.

# Integration

```text
Treasury and Liabilities authoritative records
   ↓
withdrawal authority
   ↓
cash, exposure and funding review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible withdrawal authority inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Record W1 shows approved proposed USD30 and restricted USD100 balance; no owner release evidence exists, so the observation remains unconfirmed and no withdrawal occurs.

Apply [G](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#g) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
