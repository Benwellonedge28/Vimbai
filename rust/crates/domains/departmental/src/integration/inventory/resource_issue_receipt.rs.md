<!-- Dispatch fact separate from acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify recorded resource issue reference.

# Does not own

This file does not own changing inventory or marking destination possession.

# Invariants

Seven dispatched versus six accepted leaves one in transit; requested ten does not equate to issue.

# Integration

~~~text
Inventory dispatch and destination references
   ↓
Dispatch fact separate from acceptance
   ↓
Departmental resource view
~~~

# Scalability

Page exact receipt slices.

# Determinism

Pin source owners and accepted cut.

# Resource safety

No reassign of unresolved transit unit.

# Errors

ReceiptUnknown, CustodyConflict.

# Serialization

Keep dispatched, destination accepted and unavailable details.

# Testing

**Proposed; NotRun.** 10/7/6 independently reproduced; no destination proof from issue alone.
