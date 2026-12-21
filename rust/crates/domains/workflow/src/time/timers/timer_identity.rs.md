<!-- Stable occurrence identity; planned design only, no implementation claimed. -->

# Ownership

This file owns correlating timer reports with an original scoped occurrence.

# Does not own

This file does not own calendar calculations or outgoing messages.

# Invariants

Repeat uses original Calendar occurrence rather than new event timestamp.

# Integration

~~~text
Calendar occurrence and timer registration
   ↓
Stable occurrence identity
   ↓
Review task scheduler
~~~

# Scalability

Page catch-up with scoped indexes.

# Determinism

Pin occurrence ID and calendar edition.

# Resource safety

Expiry triggers no permission or external effect by itself.

# Errors

UnknownOccurrence and MappingConflict differ.

# Serialization

Store schedule, occurrence and observed timestamp separately.

# Testing

**Proposed; NotRun.** Replay same occurrence across clock change yields one pending review.
