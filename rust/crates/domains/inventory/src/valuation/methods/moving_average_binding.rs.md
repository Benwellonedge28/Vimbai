<!-- Inventory moving average binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns moving average binding for inventory.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Preserve event-ordered qualified prior averages and never silently overwrite closed cut.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Inventory moving average binding contract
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

**Proposed; NotRun.** IC87-02 (NotRun): Consume 6 under authorized FIFO from 5 at USD 2 and then 5 at USD 3. Expected: Consumption USD 13, closing 4 units USD 12; method label alone cannot qualify. IC87-14 (NotRun): Amend freight cost after a cost period closes. Expected: Retain old snapshot and propose linked authorized correction; no silent revaluation of closed record. Module-specific check: moving average binding evidence preserves source edition and completeness; replay does not authorize a physical action.
