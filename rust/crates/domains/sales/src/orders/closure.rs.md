<!-- Sales contract: closure; planned design only, no implementation claimed. -->

# Ownership

This file owns Record commercial closure with retained outcome history.

# Does not own

This file does not own Warehouse releases or refunds.

# Invariants

Manual close cannot erase accepted quantities

# Integration

~~~text
Scoped close approval and remainder evidence
   ↓
Sales contract: closure
   ↓
Order projection
~~~

# Scalability

Recompute only affected order aggregate

# Determinism

Close as append-only revision

# Resource safety

No automatic settlement effect

# Errors

Outstanding state blocks qualified close

# Serialization

Closure ref, cut and open residual

# Testing

**Proposed; NotRun.** Cancel three of four pending and retain one open
