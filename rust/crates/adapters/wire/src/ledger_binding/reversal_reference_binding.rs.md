<!-- Ledger binding / reversal reference binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the reversal reference binding contract for Wire `ledger_binding`. The planned target `src/ledger_binding/reversal_reference_binding.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2065.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For reversal reference binding, bind the ledger binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Ledger binding / reversal reference binding
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible reversal reference binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/ledger_binding/reversal_reference_binding.rs, use an isolated fixture for this contract: For reversal reference binding, bind the ledger binding record to approved scope, version and original evidence. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
