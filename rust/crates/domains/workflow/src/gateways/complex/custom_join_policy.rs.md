<!-- Frozen branch join policy; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluating explicit completion conditions on selected fork branches.

# Does not own

This file does not own dispatching branches or inventing receipts.

# Invariants

Evaluate against the recorded branch set and approved predicate. Timeout is not completion.

# Integration

~~~text
Frozen fork and scoped outcome refs
   ↓
Frozen branch join policy
   ↓
Token progression
~~~

# Scalability

Fold per-branch states incrementally.

# Determinism

Receipt order cannot change result.

# Resource safety

No new branches admitted from the join.

# Errors

JoinPending and ConflictingReceipt differ.

# Serialization

Persist selected branches, policy version and per-branch state.

# Testing

**Proposed; NotRun.** X confirms and Y times out; both input orders remain pending.
