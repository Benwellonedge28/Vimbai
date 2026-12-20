<!-- Quarantine unsupported legacy records; planned design only, no implementation claimed. -->

# Ownership

This file owns retain inconclusive entitlement mapping without promotion.

# Does not own

This file does not own mutating legacy balance or activating new writer.

# Invariants

Two 1.75 values with different or absent units don't prove equality.

# Integration

~~~text
Original balance/units and staged normalized target
   ↓
Quarantine unsupported legacy records
   ↓
Migration review
~~~

# Scalability

Page unresolved records separately.

# Determinism

Freeze mapping version and safe reason.

# Resource safety

Legacy route stays active for quarantined unknowns.

# Errors

UnitIncomparable.

# Serialization

Keep allowed source identity and exact unit/unknown state.

# Testing

**Proposed; NotRun.** Same digits alone remain blocked.
