## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`OccurrenceTime`: on a day, or at an instant with the day it fell on there. A day is never turned into an instant (D141-A).

| Rule | Where it is tested |
| --- | --- |
| A day is not an instant | `one_source_number_in_two_books_is_two_events_and_a_day_is_not_an_instant` in `tests.rs` |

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
