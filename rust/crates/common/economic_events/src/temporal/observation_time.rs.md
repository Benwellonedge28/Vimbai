<!-- Observation civil date and time representation; planned design only, no implementation claimed. -->

# Ownership

This file owns retaining honest temporal precision of original observation.

# Does not own

This file does not own inferring timezone or converting dates by host default.

# Invariants

Civil date, instant and uncertain interval remain different input classes. An observed date does not substitute occurrence or effective time.

# Integration

~~~text
Qualified source observation and declared temporal representation
   ↓
Observation civil date and time representation
   ↓
Historical event timeline
~~~

# Scalability

Page observations via typed cutoffs.

# Determinism

Freeze source time precision and mapping edition.

# Resource safety

No guessed midnight/timezone when absent.

# Errors

UnqualifiedInstant, UnsupportedPrecision and TimeUnavailable differ.

# Serialization

Store tagged date/instant/interval and original timezone evidence if applicable.

# Testing

**Proposed; NotRun.** A source provides civil date only; keep it date-only and preserve separate recording time.
