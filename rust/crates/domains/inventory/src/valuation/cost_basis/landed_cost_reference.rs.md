<!-- Inventory landed cost reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns landed cost reference for inventory.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Consume qualified Trade and Costing evidence once, separating missing and provisional charges.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Inventory landed cost reference contract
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

**Proposed; NotRun.** IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-06 (NotRun): Allocate USD 10 ancillary cost to three equal eligible native portions. Expected: Apply declared stable cent rounding conserving 10; exact scopes retained. Module-specific check: landed cost reference evidence preserves source edition and completeness; replay does not authorize a physical action.
