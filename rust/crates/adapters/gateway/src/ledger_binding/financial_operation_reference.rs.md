<!-- Ledger binding / financial operation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the financial operation reference contract for Gateway `ledger_binding`. The planned target `src/ledger_binding/financial_operation_reference.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2136.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For financial operation reference, bind the ledger binding interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Ledger binding / financial operation reference
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible financial operation reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/ledger_binding/financial_operation_reference.rs, use an isolated fixture for this contract: For financial operation reference, bind the ledger binding interface to an approved scope and edition. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
