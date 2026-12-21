<!-- Priority policy not capacity override; planned design only, no implementation claimed. -->

# Ownership

This file owns order qualified resource requests for manual review.

# Does not own

This file does not own overriding exclusivity or releasing inventory.

# Invariants

Conflicting same-window operations require one winner at most; disjoint operation can remain independently eligible.

# Integration

~~~text
Versioned priority rules and current scope/capacity
   ↓
Priority policy not capacity override
   ↓
Resource review queue
~~~

# Scalability

Page scoped candidates with stable order.

# Determinism

Freeze rule edition and deterministic tie ordering.

# Resource safety

No priority-based capacity inflation.

# Errors

RequestConflict, PriorityPolicyMissing.

# Serialization

Keep precedence and admitted capacity proof separately.

# Testing

**Proposed; NotRun.** Two conflict and one disjoint; conservation holds regardless of ranking.
