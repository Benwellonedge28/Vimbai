<!-- Reporting automation revision contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the automation revision contract for Reporting `automation/lifecycle`. The planned target `src/automation/lifecycle/automation_revision.rs` appears in the pinned master at source line 1848.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Preserve the original automation revision source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history.

# Integration

~~~text
approved report edition and current scoped recipients
   ↓
Reporting automation revision contract
   ↓
qualified delivery handoff and status review
~~~

# Scalability

No semantic limit is imposed on eligible automation revision work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Three approved recipients yield two independently delivered receipts and one provider ACK. Show two delivered and one accepted-unconfirmed; retry original delivery ID without duplicate send. Verify the automation revision result tracks its own scoped evidence; an unavailable owner result stays unresolved.
