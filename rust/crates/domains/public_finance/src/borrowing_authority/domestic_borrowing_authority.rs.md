# Ownership

This file owns the domestic borrowing authority contract for Public Finance `borrowing_authority`. Planned target `src/borrowing_authority/domestic_borrowing_authority.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 2187. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Ceilings and escape clauses require approved instruments, version and scope. An exception is not blanket authority, expires when specified and cannot approve external payments or waive unrelated controls. Keep stock, flow and ratio criteria separate. Qualify domestic borrowing authority against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

Domestic classification is sourced from owner evidence rather than from the denominated currency.

# Integration

```text
authorized fiscal instruments and policy inputs
   ↓
domestic borrowing authority
   ↓
independent authority and compliance decisions
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible domestic borrowing authority inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `RuleUnavailable`, `ExceptionExpired`, `ConstraintViolation`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RuleId`, `RuleRevision`, `InstrumentRef`, `EffectivePeriod`, `LimitBasis`, `ExceptionId`, `ApprovalReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Load equal USD records with domestic and external source labels. Their projections retain different categories even though the amounts and currency agree.

Original acceptance context: Apply [D](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#d) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
