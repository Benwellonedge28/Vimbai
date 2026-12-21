<!-- Project outstanding conditions; planned design only, no implementation claimed. -->

# Ownership

This file owns Track unresolved conditions per line at named cut.

# Does not own

This file does not own Condition approval issuance.

# Invariants

Every closure maps to its current condition revision

# Integration

~~~text
Buyer resolution evidence
   ↓
Project outstanding conditions
   ↓
Case view
~~~

# Scalability

Cursor by condition ID

# Determinism

Pin cutoff and owner order

# Resource safety

Hide unauthorized condition detail

# Errors

Unknown expiry not completed

# Serialization

Condition key, revision, status and cut

# Testing

**Proposed; NotRun.** Stale proof does not close revised condition
