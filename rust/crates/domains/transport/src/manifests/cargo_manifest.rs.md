<!-- Transport cargo manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns exact cargo line coverage.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Distinguish declared, loaded and independently reconciled cargo count, with verified zero explicit.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Transport cargo manifest contract
   ↓
qualified transport, stock or commercial consumers
~~~

# Scalability

No semantic limit is imposed on eligible shipments, legs or records. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

# Testing

**Proposed; NotRun.** LT83-01 (NotRun): Dispatch ten crates, admit eight at handover, and accept seven at delivery. Expected: Keep dispatched 10, custody 8, accepted 7 and unresolved differences distinct. LT83-16 (NotRun): Reconcile trip with explicit zero cargo and another with missing manifest evidence. Expected: Report observed zero and missing coverage separately; no inferred completion. Module-specific check: cargo manifest evidence preserves source edition and completeness; replay does not authorize a physical action.
