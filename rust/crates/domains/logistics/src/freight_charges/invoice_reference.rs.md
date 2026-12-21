<!-- Logistics invoice reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns invoice reference for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Link immutable invoice source, exact line and evidence scope; receipt doesn't prove posting or settlement.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics invoice reference contract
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

**Proposed; NotRun.** LT83-09 (NotRun): Allocate USD 12 freight exactly over three eligible lines with one prior duplicate receipt. Expected: Admit source charge once and conserve USD 12 under declared allocation method. LT83-11 (NotRun): Verify payment of USD 60 against USD 100 confirmed documentary obligation. Expected: Outstanding 40; verified settlement, application and posting remain independent. Module-specific check: invoice reference evidence preserves source edition and completeness; replay does not authorize a physical action.
