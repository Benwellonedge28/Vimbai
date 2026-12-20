<!-- Inventory material reservation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns material reservation for inventory.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Fence available units and expected revision under original operation.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Inventory material reservation contract
   ↓
authorized inventory, Costing or Accounting consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. Module-specific check: material reservation evidence preserves source edition and completeness; replay does not authorize a physical action.
