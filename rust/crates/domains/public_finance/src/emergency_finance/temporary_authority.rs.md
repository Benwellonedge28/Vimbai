# Ownership

This file owns the temporary authority contract for Public Finance `emergency_finance`. Planned target `src/emergency_finance/temporary_authority.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1409. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Ceilings and escape clauses require approved instruments, version and scope. An exception is not blanket authority, expires when specified and cannot approve external payments or waive unrelated controls. Keep stock, flow and ratio criteria separate. Qualify temporary authority against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

Store the declared expiry and original mandate version on each temporary context reference; later instruments cannot rewrite history.

# Integration

```text
authorized fiscal instruments and policy inputs
   ↓
temporary authority
   ↓
independent authority and compliance decisions
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible temporary authority inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `RuleUnavailable`, `ExceptionExpired`, `ConstraintViolation`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RuleId`, `RuleRevision`, `InstrumentRef`, `EffectivePeriod`, `LimitBasis`, `ExceptionId`, `ApprovalReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Temporary reference T1 expires day 5 and T2 starts day 8; on day 6 the recorded reference is expired, and T1 audit history remains unchanged.

Apply [D](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#d) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
