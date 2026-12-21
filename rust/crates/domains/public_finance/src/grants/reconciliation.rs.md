<!-- Restricted grant balance and outgoing status; planned design only, no implementation claimed. -->

# Ownership

This file owns matching scoped grant allocations to approved uses and recipient proof.

# Does not own

This file does not own transmitting funds or confirming receipt for the recipient.

# Invariants

Unassigned amount, allocated outgoing amount and receiver-observed receipt are separate states.

# Integration

~~~text
Qualified grant allocations and owner confirmations
   ↓
Restricted grant balance and outgoing status
   ↓
Grant oversight
~~~

# Scalability

Page programmes and exact currency totals.

# Determinism

Pin eligible purpose and agreement revision.

# Resource safety

Do not expose unrelated donor information or mislabel unpaid as received.

# Errors

ScopeMismatch, UnconfirmedRecipient and OverAllocation differ.

# Serialization

Store exact allocation and source/recipient references separately.

# Testing

**Proposed; NotRun.** USD60+USD30 allocated from USD100 leaves USD10 unassigned; USD60 without recipient proof stays unconfirmed as received.
