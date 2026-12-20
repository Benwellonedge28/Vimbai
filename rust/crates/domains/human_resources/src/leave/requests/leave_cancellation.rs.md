<!-- Pending cancel never resets consumed history; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact current decision on original request.

# Does not own

This file does not own undoing already admitted entitlement debit.

# Invariants

Original pending0.75 may cancel without consumption; previously applied 0.75 requires separate correction, not automatic recredit.

# Integration

~~~text
Original request and current owner consumption proof
   ↓
Pending cancel never resets consumed history
   ↓
Leave mutation review
~~~

# Scalability

Resolve eligible pending portions by original id.

# Determinism

Pin current version and consumed status.

# Resource safety

No implicit restore while consumption unknown.

# Errors

CancellationConflict, ConsumptionUnknown.

# Serialization

Keep cancellation and actual movement separate.

# Testing

**Proposed; NotRun.** Cancel after accepted receipt and preserve current 1.75 pending separate correction.
