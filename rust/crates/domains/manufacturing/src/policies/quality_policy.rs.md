<!-- Quality policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns reference to separately qualified release disposition.

# Does not own

This file does not own physical tests or any technical procedure.

# Invariants

Completed quantity does not substitute for a release decision.

# Integration

~~~text
Quality authority receipt
   ↓
Quality policy binding
   ↓
Work read projection
~~~

# Scalability

Resolve exact disposition edges per lot.

# Determinism

Pin lot and disposition version.

# Resource safety

Unknown release stays unknown.

# Errors

UnqualifiedRelease, MixedCut.

# Serialization

Store released quantity separate from complete count.

# Testing

**Proposed; NotRun.** Ten complete, eight released and six stock accepted stay distinct.
