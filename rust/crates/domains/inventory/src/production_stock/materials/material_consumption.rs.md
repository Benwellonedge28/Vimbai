<!-- Inventory material consumption contract; planned design only, no implementation claimed. -->

# Ownership

This file owns material consumption for inventory.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Separate physical issue, actual weighted usage and confirmed consumption, with once-only source linkage.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Inventory material consumption contract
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

**Proposed; NotRun.** IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved. Module-specific check: material consumption evidence preserves source edition and completeness; replay does not authorize a physical action.
