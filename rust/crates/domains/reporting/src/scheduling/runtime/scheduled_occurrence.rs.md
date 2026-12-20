<!-- Scheduled Occurrence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scheduled occurrence contract for Reporting `scheduling/runtime`. The pinned owner design declares `src/scheduling/runtime/scheduled_occurrence.rs` at line 1884.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Keep scheduled occurrence pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
approved report edition and current scoped recipients
   ↓
Scheduled Occurrence evidence boundary
   ↓
qualified delivery handoff and status review
~~~

# Scalability

No semantic limit is imposed on eligible scheduled occurrence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Three approved recipients yield two independently delivered receipts and one provider ACK. Show two delivered and one accepted-unconfirmed; retry original delivery ID without duplicate send. At the scheduled occurrence boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Keep scheduled occurrence pinned to authorized edition, recipient scope and original operation. Compare the independent source result, not an inferred write.
