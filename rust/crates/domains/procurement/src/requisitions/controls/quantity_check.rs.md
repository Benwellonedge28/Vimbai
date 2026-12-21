<!-- Check requisition usage; planned design only, no implementation claimed. -->

# Ownership

This file owns Verify exact requested quantity against qualified capacity when backed by agreement.

# Does not own

This file does not own Agreement amendment or stock movement.

# Invariants

Quantity check is advisory until durable expected-version admission

# Integration

~~~text
Common units and agreement proof
   ↓
Check requisition usage
   ↓
Requisition gate
~~~

# Scalability

Use indexed release totals at pinned cut

# Determinism

Normalize only via qualified Common unit mapping

# Resource safety

No arithmetic across incompatible units

# Errors

Stale snapshot distinct from insufficient

# Serialization

Exact quantity, unit and capacity revision

# Testing

**Proposed; NotRun.** Two eight-unit attempts against 12 permit only one durable admission
