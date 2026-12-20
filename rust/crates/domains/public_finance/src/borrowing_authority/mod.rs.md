<!-- Src Borrowing Authority interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `borrowing_authority_revision.rs`, `legislative_approval_reference.rs`. The pinned owner design declares `src/borrowing_authority/mod.rs` at line 2180.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ceilings and escape clauses require approved instruments, version and scope. An exception is not blanket authority, expires when specified and cannot approve external payments or waive unrelated controls. Keep stock, flow and ratio criteria separate. Expose these declared child interfaces: `annual_borrowing_authority.rs`, `borrowing_authorisation.rs`, `borrowing_authority_expiry.rs`, `borrowing_authority_revision.rs`, `borrowing_ceiling.rs`, `borrowing_purpose.rs`, `borrowing_utilisation_reference.rs`, `domestic_borrowing_authority.rs`, `external_borrowing_authority.rs`, `legislative_approval_reference.rs`, `multi_year_borrowing_authority.rs`, `subnational_borrowing_authority.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `borrowing_authority_revision.rs`, `legislative_approval_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized fiscal instruments and policy inputs
   ↓
Src Borrowing Authority interface composition
   ↓
independent authority and compliance decisions
~~~

# Scalability

No semantic limit is imposed on eligible borrowing authority module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `RuleUnavailable`, `ExceptionExpired`, `ConstraintViolation`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RuleId`, `RuleRevision`, `InstrumentRef`, `EffectivePeriod`, `LimitBasis`, `ExceptionId`, `ApprovalReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An emergency instrument allows a specific purpose until a fixture deadline. Same amount under another purpose or after that deadline is rejected, while preserved earlier evidence remains verifiable. For this module, compare closure over `borrowing_authority_revision.rs`, `legislative_approval_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
