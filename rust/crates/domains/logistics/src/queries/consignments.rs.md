<!-- Scoped consignment list; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped consignment list at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

One request appears without implying carrier pickup.

# Integration

~~~text
Qualified logistics administrative evidence for consignments
   ↓
Scoped consignment list
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed consignments records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating scoped consignment list.

# Resource safety

Keep unauthorized or incomplete rows outside published scoped consignment list and never mutate source evidence on retry.

# Errors

IncompleteConsignmentsEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: One request appears without implying carrier pickup. Verify no physical or posting side effects.
