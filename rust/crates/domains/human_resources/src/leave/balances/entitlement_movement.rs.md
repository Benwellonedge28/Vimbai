<!-- Once-only leave consumption; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify approved exact movement against entitlement.

# Does not own

This file does not own approving leave or executing encashment.

# Invariants

Request 0.75 days does not consume; approved 0.75 from 2.50 leaves 1.75 once.

# Integration

~~~text
Exact original entitlement and approved consumption receipt
   ↓
Once-only leave consumption
   ↓
Leave balance projection
~~~

# Scalability

Serialize per entitlement scope.

# Determinism

Bind calendar/day basis and original operation.

# Resource safety

No duplicate decrement or unit fallback.

# Errors

InsufficientEntitlement and QuantityUnknown.

# Serialization

Preserve request, admitted delta and after-balance in exact units.

# Testing

**Proposed; NotRun.** Replay accepted movement remains 1.75.
