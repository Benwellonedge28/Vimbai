<!-- Overlapping service corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns overlap evidence for source intervals and corrections.

# Does not own

This file does not own employment record ownership or entitlement award.

# Invariants

Preserve prior source records and do not double-credit intersecting periods before authorized disposition.

# Integration

~~~text
Original and corrected service intervals
   ↓
Overlapping service corrections
   ↓
Benefit assessor
~~~

# Scalability

Page indexed windows.

# Determinism

Pin interval rules and stable sort.

# Resource safety

Do not reveal other members’ service records.

# Errors

MalformedInterval and UnresolvedOverlap differ.

# Serialization

Store endpoints, lineage and resolution status.

# Testing

**Proposed; NotRun.** An overlapping corrected interval does not increase credited service before disposition.
