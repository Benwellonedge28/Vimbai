<!-- Manufacturing reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns final output lineage and cut.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Validate receipt links and lot identities, preserving difference between registered and accepted counts.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Manufacturing reconciliation contract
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

**Proposed; NotRun.** MC86-05 (NotRun): Inventory confirms stock receipt of seven out of eight admitted pieces and loses the reply. Expected: Resolve original receipt once; retain one quality-admitted piece not received. MC86-13 (NotRun): Restore matching costs but swap input lot versus finished output links. Expected: Refuse activation and preserve prior histories and staged differing relations. Module-specific check: reconciliation evidence preserves source edition and completeness; replay does not authorize a physical action.
