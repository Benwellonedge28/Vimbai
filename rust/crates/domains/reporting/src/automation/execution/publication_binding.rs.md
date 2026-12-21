<!-- Publication Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication binding contract for Reporting `automation/execution`. The pinned owner design declares `src/automation/execution/publication_binding.rs` at line 1839.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Qualify publication binding against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

# Integration

~~~text
approved report edition and current scoped recipients
   ↓
Publication Binding evidence boundary
   ↓
qualified delivery handoff and status review
~~~

# Scalability

No semantic limit is imposed on eligible publication binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Three approved recipients yield two independently delivered receipts and one provider ACK. Show two delivered and one accepted-unconfirmed; retry original delivery ID without duplicate send. At the publication binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Qualify publication binding against current authority for the exact audience and artifact edition. Compare the independent source result, not an inferred write.
