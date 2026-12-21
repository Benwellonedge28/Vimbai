<!-- Link acceptance proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry scoped buyer inspection proof distinct from delivery.

# Does not own

This file does not own Supplier dispatch or stock reconciliation.

# Invariants

Delivery alone never supplies acceptance reference

# Integration

~~~text
Qualified inspection owner
   ↓
Link acceptance proof
   ↓
Match preflight
~~~

# Scalability

Fetch links once per scoped receipt revision

# Determinism

Same proof yields same qualifying membership

# Resource safety

No promotion of held states on replay

# Errors

Absent proof is pending not accepted

# Serialization

Line key, disposition, adopted evidence revision

# Testing

**Proposed; NotRun.** Repeat nine accepted and one held without increasing totals
