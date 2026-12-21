<!-- Manufacturing output grading contract; planned design only, no implementation claimed. -->

# Ownership

This file owns quality class applications.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Version qualified disposition per portion and identity; failed rework remains rejected.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Manufacturing output grading contract
   ↓
qualified operations, inventory or accounting consumers
~~~

# Scalability

No semantic limit is imposed on qualified lines, quantities or history. Use explicit resource budgets and no silent truncation.

# Determinism

Pin stable identity, unit, policy, effective dates and ordering.

# Resource safety

Use Safe Rust, checked arithmetic, bounded reads and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused, stale revision and unauthorized.

# Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

# Testing

**Proposed; NotRun.** MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. Module-specific check: output grading evidence preserves source edition and completeness; replay does not authorize a physical action.
