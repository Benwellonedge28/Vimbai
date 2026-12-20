<!-- Exceptional Procurement Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the exceptional procurement reference contract for Public Finance `emergency_finance`. Planned target `src/emergency_finance/exceptional_procurement_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1407. No Rust crate exists here at this pin. The pinned owner design declares `src/emergency_finance/exceptional_procurement_reference.rs` at line 1407.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Ceilings and escape clauses require approved instruments, version and scope. An exception is not blanket authority, expires when specified and cannot approve external payments or waive unrelated controls. Keep stock, flow and ratio criteria separate. Use the versioned qualified exceptional procurement reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
authorized fiscal instruments and policy inputs
   ↓
Exceptional Procurement Reference
   ↓
independent authority and compliance decisions
~~~

# Scalability

No semantic limit is imposed on eligible exceptional procurement reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `RuleUnavailable`, `ExceptionExpired`, `ConstraintViolation`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RuleId`, `RuleRevision`, `InstrumentRef`, `EffectivePeriod`, `LimitBasis`, `ExceptionId`, `ApprovalReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An emergency instrument allows a specific purpose until a fixture deadline. Same amount under another purpose or after that deadline is rejected, while preserved earlier evidence remains verifiable. File-specific assertion: Ceilings and escape clauses require approved instruments, version and scope. Use synthetic typed records only; verify no owner mutation is inferred from this result.
