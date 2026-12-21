<!-- Receipt resolution without guessing trip; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve missing carrier-owner result disclosure.

# Does not own

This file does not own booking or redispatching .

# Invariants

Accepted service request does not imply Transport carrier receipt; repeat lookup with original purpose and scope.

# Integration

~~~text
Original request ID and Transport readback
   ↓
Receipt resolution without guessing trip
   ↓
Consignment recovery
~~~

# Scalability

Page pending original IDs.

# Determinism

Keep same request correlation on uncertain response.

# Resource safety

No automatic new carrier request.

# Errors

CarrierOutcomeUnknown and ConfirmedAbsent differ.

# Serialization

Preserve request and optional qualifying confirmation.

# Testing

**Proposed; NotRun.** No confirmation leaves pickup unverified after restart.
