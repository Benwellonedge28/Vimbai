<!-- Reconcile verified milestone slices; planned design only, no implementation claimed. -->

# Ownership

This file owns compare expected, observed and independently accepted parts.

# Does not own

This file does not own amending deliverable status.

# Invariants

Observed eight of 10, six accepted; unverified fixes remain open.

# Integration

~~~text
Expected and two evidence streams
   ↓
Reconcile verified milestone slices
   ↓
Milestone exception review
~~~

# Scalability

Page by disjoint item sets.

# Determinism

Match scoped identities not totals.

# Resource safety

No inferred acceptance from correction status.

# Errors

ReconciliationIncomplete.

# Serialization

Store candidate gap and unresolved issue refs.

# Testing

**Proposed; NotRun.** Assert values 10/8/6 and distinct unresolved items.
