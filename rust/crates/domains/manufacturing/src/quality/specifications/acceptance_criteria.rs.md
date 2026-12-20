<!-- Manufacturing acceptance criteria contract; planned design only, no implementation claimed. -->

# Ownership

This file owns approved edition of quality rules.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Require approved product/process version and test basis for exact lot portion.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Manufacturing acceptance criteria contract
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

**Proposed; NotRun.** MC86-01 (NotRun): Publish one routing, approve revision A, then change required inspection in B. Expected: A remains historical; B cannot activate on A approval. MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. Module-specific check: acceptance criteria evidence preserves source edition and completeness; replay does not authorize a physical action.
