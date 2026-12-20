<!-- Reference handling costs; planned design only, no implementation claimed. -->

# Ownership

This file owns Tag warehouse handling expense evidence against exact trade line.

# Does not own

This file does not own Warehouse workflow or payable admission.

# Invariants

A charge for unrelated handling cannot be associated by amount

# Integration

~~~text
Authorized handling fee observation
   ↓
Reference handling costs
   ↓
Landed-cost coordination
~~~

# Scalability

Group by ledger-independent charge ID

# Determinism

Canonical related-line order

# Resource safety

Reject unauthorized warehouse identifiers

# Errors

Missing lineage blocks allocation

# Serialization

Charge source, order lines and exact amount

# Testing

**Proposed; NotRun.** Same charge amount on wrong order stays separate
