<!-- Api-Server distributed operation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed operation binding contract for Api Server `distributed`. The planned target `src/distributed/distributed_operation_binding.rs` appears in the pinned master at source line 3960.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For distributed operation binding, validate the applicable distributed interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
approved original business intent and durable owner evidence
   ↓
Api-Server distributed operation binding
   ↓
scope-bound command receipt and restart
~~~

# Scalability

No semantic limit is imposed on eligible distributed operation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A durable ledger commit loses its response. Resolve original operation to the existing receipt; cancellation cannot undo it, and calling the same intent again must not post twice. Separately verify this distributed operation binding read model reports unavailable rather than making an unqualified owner result appear complete.
