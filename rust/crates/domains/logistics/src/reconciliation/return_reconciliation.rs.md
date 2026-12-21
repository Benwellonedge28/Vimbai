<!-- Return and original shipment preserved; planned design only, no implementation claimed. -->

# Ownership

This file owns compare separate return proof against original without overwriting.

# Does not own

This file does not own refunds or resale.

# Invariants

Independently accepted return updates its own receipt only; original shipment unchanged.

# Integration

~~~text
Original shipment and separately qualified reverse receipt
   ↓
Return and original shipment preserved
   ↓
Returns projection
~~~

# Scalability

Page separate lineage and cuts.

# Determinism

Match return line scope and original identity.

# Resource safety

Avoid second receipt or attempted refund.

# Errors

ReturnProofMissing, LinkMismatch.

# Serialization

Retain original and return IDs separately.

# Testing

**Proposed; NotRun.** Accepted reverse receipt leaves original dispatched count unchanged.
