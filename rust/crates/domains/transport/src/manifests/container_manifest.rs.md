<!-- Transport container manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns seal and package scope.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Bind exact seal/container and shipment; same mass doesn't prove identity.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Transport container manifest contract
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

**Proposed; NotRun.** LT83-03 (NotRun): Receive two different seal observations under the same shipment and source event. Expected: Quarantine conflict and leave custody condition unresolved. LT83-12 (NotRun): Swap two equal-weight consignment or party IDs during migration. Expected: Reject activation while preserving staged originals and prior read history. Module-specific check: container manifest evidence preserves source edition and completeness; replay does not authorize a physical action.
