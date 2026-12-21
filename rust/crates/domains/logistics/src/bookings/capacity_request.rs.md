<!-- Capacity request scope; planned design only, no implementation claimed. -->

# Ownership

This file owns capture requested amount separately from admitted capacity.

# Does not own

This file does not own committing spaces or sending instructions.

# Invariants

Request 12 against capacity 10 remains request 12 with unallocated 2, not full terminal booking.

# Integration

~~~text
Demand scope and qualified availability snapshot
   ↓
Capacity request scope
   ↓
Carrier allocation planner
~~~

# Scalability

Partition requests by service occurrence.

# Determinism

Use exact units and qualified revision.

# Resource safety

Never auto-book or clamp requested amount.

# Errors

InsufficientCapacity, AvailabilityUnknown.

# Serialization

Retain requested quantity and eligible recommendation separately.

# Testing

**Proposed; NotRun.** Show 12 requested and shortage 2, no committed booking.
