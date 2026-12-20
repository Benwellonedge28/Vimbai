<!-- Bound interest acceptance by available capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns eligible remaining units under qualified scope.

# Does not own

This file does not own settlement or legal title determination.

# Invariants

Use exact current available amount and compare-and-commit; oversized request always refuses

# Integration

~~~text
Eligible renunciation evidence
   ↓
Bound interest acceptance by available capacity
   ↓
Interest application
~~~

# Scalability

Index capacity per scoped action with stable revision

# Determinism

Evaluate 6 and 7 against exact current remaining

# Resource safety

No order-dependent acceptance of excessive application

# Errors

InsufficientCapacity

# Serialization

ActionId, amount, expected revision and OpId

# Testing

**Proposed; NotRun.** Ten minus four leaves six; concurrent seven rejects while six applies once.
