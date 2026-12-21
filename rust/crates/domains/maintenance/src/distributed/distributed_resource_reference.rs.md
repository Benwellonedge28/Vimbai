<!-- Maintenance distributed resource reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed resource reference contract for Maintenance `distributed`. The planned target `src/distributed/distributed_resource_reference.rs` appears in the pinned master at source line 3050.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. For distributed resource reference, carry distributed data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
versioned work-order history and verified operation receipts
   ↓
Maintenance distributed resource reference contract
   ↓
scoped migration and restart
~~~

# Scalability

No semantic limit is imposed on eligible distributed resource reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused. Verify the distributed resource reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
