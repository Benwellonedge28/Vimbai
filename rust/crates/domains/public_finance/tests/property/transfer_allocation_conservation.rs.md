<!-- Transfer Allocation Conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns the transfer allocation conservation verification fixture for Public Finance `tests/property`. Planned target `tests/property/transfer_allocation_conservation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 4175. No Rust crate exists here at this pin. The pinned owner design declares `tests/property/transfer_allocation_conservation.rs` at line 4175.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Use authorized synthetic fiscal records for transfer allocation conservation; vary replays, scope mismatch and evidence loss. Verify exact eligible states and absence of duplicated effects.

# Integration

~~~text
original scoped operation and qualified owner effect evidence
   ↓
Transfer Allocation Conservation
   ↓
durable fiscal coordination and replay
~~~

# Scalability

No semantic limit is imposed on eligible transfer allocation conservation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected. For the transfer allocation conservation boundary, assert the named invariant without changing owner state; record missing coverage separately.
