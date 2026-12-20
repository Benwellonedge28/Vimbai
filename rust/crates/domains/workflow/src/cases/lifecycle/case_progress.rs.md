<!-- Progress tracks per-step truth; planned design only, no implementation claimed. -->

# Ownership

This file owns expose selected and completed node statuses separately.

# Does not own

This file does not own dispatching actions or approving completion.

# Invariants

Confirming X must not advance Y after timeout or reorder.

# Integration

~~~text
Selected nodes and original receipts
   ↓
Progress tracks per-step truth
   ↓
Authorized case view
~~~

# Scalability

Index only scoped instance/node refs.

# Determinism

Stable graph definition selects same nodes.

# Resource safety

Remove protected details by role.

# Errors

OutcomeUnknown and NotSelected differ.

# Serialization

Keep scope, node state and receipt presence.

# Testing

**Proposed; NotRun.** Reordered receipts preserve one confirmed node only.
