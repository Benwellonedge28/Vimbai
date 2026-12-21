<!-- Available stock projection; planned design only, no implementation claimed. -->

# Ownership

This file owns eligible on-hand net of applied commitments.

# Does not own

This file does not own approval of reservations.

# Invariants

Consignment is excluded from owned availability unless explicitly qualified for that policy.

# Integration

~~~text
Scoped position and reservation facts
   ↓
Available stock projection
   ↓
Allocation planner
~~~

# Scalability

Project incrementally by position key.

# Determinism

Use one consistent cut per underlying view.

# Resource safety

Projection cannot admit competing mutations.

# Errors

MixedCut, IneligibleOwnership.

# Serialization

Bind exact amounts to ownership, position and cut.

# Testing

**Proposed; NotRun.** Ten owned and three consigned show owned availability ten before reservation.
