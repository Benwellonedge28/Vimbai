<!-- Independent Costing receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify final owner attribution evidence without conflating legacy output.

# Does not own

This file does not own applying allocations or asserting posting.

# Invariants

USD90 and certified headcount 2:1 need independent 60/30 outcome; legacy equal 45/45 remains unqualified for measured allocation.

# Integration

~~~text
Costing proof and original driver refs
   ↓
Independent Costing receipt
   ↓
Departmental allocation projection
~~~

# Scalability

Resolve scoped receipt groups under bounded work.

# Determinism

Pin driver edition and actual pool ID.

# Resource safety

Reject equal totals with wrong identity/method.

# Errors

AllocationReceiptMismatch, PoolIncomplete.

# Serialization

Store qualified owner receipt, scheme and exact part amounts.

# Testing

**Proposed; NotRun.** Legacy 45/45 still visible but not certified headcount allocation.
