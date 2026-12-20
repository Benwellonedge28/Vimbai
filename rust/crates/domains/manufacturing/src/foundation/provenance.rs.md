<!-- Administrative handoff lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns source action reference chain.

# Does not own

This file does not own downstream owner receipt issuance.

# Invariants

Numerical equality does not establish line or job identity.

# Integration

~~~text
Work order reviewer
   ↓
Administrative handoff lineage
   ↓
Costing and Inventory liaison
~~~

# Scalability

Walk referenced edges under a bounded traversal budget.

# Determinism

Stable edge key and version on replay.

# Resource safety

Missing source connection stays unresolved.

# Errors

UnqualifiedLink, WrongLine.

# Serialization

Store origin job, line, scope and source revision.

# Testing

**Proposed; NotRun.** Equal quantities on different lines do not resolve handoff.
