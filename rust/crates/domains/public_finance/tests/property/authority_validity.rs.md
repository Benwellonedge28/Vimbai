# Ownership

This file owns the authority validity verification fixture for Public Finance `tests/property`. Planned target `tests/property/authority_validity.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 4172. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Exercise scope, purpose, currency, original issuer, approval edition and validity boundaries independently; a mismatch in one dimension blocks qualification.

Authority must match exact issuer record, current period and scoped fund at the owner's validation boundary, even when a stale document has equal amount.

# Integration

```text
original scoped operation and qualified owner effect evidence
   ↓
authority validity
   ↓
durable fiscal coordination and replay
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible authority validity inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Generate internal authorization fixtures spanning boundary dates D1/D2. Validate D1 active authority and reject explicit expired authority on D2 with no effect receipt.

Original acceptance context: Apply [Q](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
