<!-- Eligible accessible slot admission; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped compatible accommodation capacity and reservation.

# Does not own

This file does not own diagnosing the passenger, dispatch or charging.

# Invariants

Do not infer accommodation capability from ordinary free seats. Require proven eligible capacity and compatible slot in half-open interval; guard concurrent claims on exact occurrence. Unknown result does not release committed capacity.

# Integration

~~~text
Authorized capacity evidence and scoped request
   ↓
Eligible accessible slot admission
   ↓
Transport assignment
~~~

# Scalability

Page exact interval capacities without imposing a semantic service cap.

# Determinism

Pin capability type, occurrence, revision and original operation.

# Resource safety

Keep assistance information private and expose only qualified availability.

# Errors

AccommodationUnverified, CapacityConflict, OutcomeUnknown.

# Serialization

Scope, occurrence, interval, capability and receipt reference.

# Testing

**Proposed; NotRun.** Single slot 08:00–09:00 receives two claims, one qualifies. Adjacent 09:00–10:00 does not overlap.
