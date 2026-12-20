<!-- Partial custody receipt partitions; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped holder transfer and unresolved quantities.

# Does not own

This file does not own inventory acceptance, ownership, or accounting recognition.

# Invariants

Confirm exact units whose receiving evidence matches offer, recipient and original holder revision. Rejected, unoffered and unknown remain in distinct prior/unresolved states. Financial or Inventory effects need independent evidence. Equal count with crossed holders fails cutover.

# Integration

~~~text
Qualified handover offer and receiving outcome
   ↓
Partial custody receipt partitions
   ↓
Logistics and Inventory reconciliation
~~~

# Scalability

Page disjoint quantity partitions and preserve denominator.

# Determinism

Freeze holder pair, unit, source and original transfer.

# Resource safety

No custody update from wrong-scope evidence.

# Errors

CustodyIdentityMismatch, PartitionConflict, OutcomeUnknown.

# Serialization

Holder/revision pair, quantity/unit and disjoint result refs.

# Testing

**Proposed; NotRun.** 7 accepted, 1 refused, 2 not offered: only 7 leave prior holder. Lost reply recovers original and does not move another carton.
