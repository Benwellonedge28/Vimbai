<!-- Occurrence time does not inherit observation or recording time; planned design only, no implementation claimed. -->

# Ownership

This file owns typed occurrence time provenance for scoped economic facts.

# Does not own

This file does not own calendar conversions or deciding ledger recognition period.

# Invariants

Record source occurrence as civil date, instant or explicit unknown plus original precision; observed, recorded and effective times remain independent qualifiers. Equal IDs between source producers or Books must not merge temporal facts. A missing instant never inherits recorder timestamp.

# Integration

~~~text
Scoped owner source event and its exact time evidence
   ↓
Occurrence time does not inherit observation or recording time
   ↓
Economic fact registry and temporal consumers
~~~

# Scalability

Page provenance timelines preserving missing and approximate facts.

# Determinism

Pin scope, source identity and temporal basis edition for immutable replay.

# Resource safety

Reject unauthorized time evidence and never infer UTC from bare date.

# Errors

OccurrenceTimeUnknown, OffsetUnqualified, ScopeMismatch.

# Serialization

Event ID, occurrence discriminant, precision and independent observation/record/effective stamps.

# Testing

**Proposed; NotRun.** Civil date occurrence with exact observation instant still has no occurrence instant; same source label in different Books remains distinct.
