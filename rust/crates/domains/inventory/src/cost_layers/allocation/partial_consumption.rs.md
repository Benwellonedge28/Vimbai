<!-- Inventory partial consumption contract; planned design only, no implementation claimed. -->

# Ownership

This file owns layer capacity and exact basis.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Consume exact part and preserve qualified residue in the same original layer.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Inventory partial consumption contract
   ↓
qualified movement, custody or reporting consumers
~~~

# Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

# Determinism

Pin stable identity, version, eligibility, units and ordering.

# Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

# Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

# Serialization

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

# Testing

**Proposed; NotRun.** IC87-02 (NotRun): Consume 6 under authorized FIFO from 5 at USD 2 and then 5 at USD 3. Expected: Consumption USD 13, closing 4 units USD 12; method label alone cannot qualify. IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. Module-specific check: partial consumption evidence preserves source edition and completeness; replay does not authorize a physical action.
