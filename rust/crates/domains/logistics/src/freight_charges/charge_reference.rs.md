<!-- Logistics charge reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns charge reference for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Bind stable owner charge and route leg so duplicate invoice lines cannot double allocate.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics charge reference contract
   ↓
authorized logistics, Inventory or Costing consumer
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

**Proposed; NotRun.** LT83-08 (NotRun): Receive three accepted line costs USD 70 goods, USD 10 freight and USD 5 verified handling, with duty unknown. Expected: Show known subtotal USD 85 and incomplete duty; no final landed cost. LT83-09 (NotRun): Allocate USD 12 freight exactly over three eligible lines with one prior duplicate receipt. Expected: Admit source charge once and conserve USD 12 under declared allocation method. Module-specific check: charge reference evidence preserves source edition and completeness; replay does not authorize a physical action.
