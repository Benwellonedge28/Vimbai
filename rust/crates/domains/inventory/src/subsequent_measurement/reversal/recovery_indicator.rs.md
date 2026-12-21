<!-- Inventory recovery indicator contract; planned design only, no implementation claimed. -->

# Ownership

This file owns recovery indicator for inventory.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Keep evidence-supported recovery indicator distinct from observed cash or recovered stock.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Inventory recovery indicator contract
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

**Proposed; NotRun.** IC87-07 (NotRun): Write down lot from USD 100 to USD 70; later qualified recoverable value 110. Expected: Candidate reversal must not exceed applicable prior 30, under independently approved policy and ledger receipts. IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. Module-specific check: recovery indicator evidence preserves source edition and completeness; replay does not authorize a physical action.
