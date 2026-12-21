<!-- Missing clock event remains unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns represent uncovered observation interval explicitly.

# Does not own

This file does not own declaring absence or adverse action.

# Invariants

Missing attendance cannot establish no worker presence or adjust the nine appointments.

# Integration

~~~text
Expected attendance window and observed coverage
   ↓
Missing clock event remains unknown
   ↓
Roster evidence view
~~~

# Scalability

Report gaps by partition with bounded windows.

# Determinism

Pin coverage basis and effective dates.

# Resource safety

No inference from missing event.

# Errors

CoverageUnknown.

# Serialization

Keep gap and actual presence states separate.

# Testing

**Proposed; NotRun.** Omit one event; status unknown, staffing forecast unchanged.
