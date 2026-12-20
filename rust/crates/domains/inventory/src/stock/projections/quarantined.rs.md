<!-- Quarantined position view; planned design only, no implementation claimed. -->

# Ownership

This file owns stock quarantine disclosure with lot identity.

# Does not own

This file does not own release decision.

# Invariants

A delivery receipt cannot clear active quarantine.

# Integration

~~~text
Inventory quarantine receipt
   ↓
Quarantined position view
   ↓
Availability reader
~~~

# Scalability

Read descendants through bounded indexed edges.

# Determinism

Stable lineage at stored review cut.

# Resource safety

Do not expose neighboring lots across Books.

# Errors

QuarantineCutUnavailable, WrongScope.

# Serialization

Encode lot, restriction and authority ref.

# Testing

**Proposed; NotRun.** A separately delivered recalled lot remains unavailable after the delivery update.
