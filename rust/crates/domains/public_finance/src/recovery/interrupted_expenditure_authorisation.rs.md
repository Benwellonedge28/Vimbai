<!-- Public_Finance interrupted expenditure authorisation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted expenditure authorisation contract for Public Finance `recovery`. Planned target `src/recovery/interrupted_expenditure_authorisation.rs` appears in the pinned master at source line 3613. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. For interrupted expenditure authorisation, reconcile original operation and expected authority revision before retry; stale or unknown outcome cannot create a replacement effect.

# Integration

~~~text
original scoped operation and qualified owner effect evidence
   ↓
Public_Finance interrupted expenditure authorisation contract
   ↓
durable fiscal coordination and replay
~~~

# Scalability

No semantic limit is imposed on eligible interrupted expenditure authorisation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Provide reviewed interrupted expenditure authorisation evidence for fictional revision 1 and substitute revision 2. The earlier review is historical only; issue no operative approval and make no external or financial change.
