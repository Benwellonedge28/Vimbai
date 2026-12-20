<!-- Budget edition effective chronology; planned design only, no implementation claimed. -->

# Ownership

This file owns effective date and recorded time for edition lookup.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Do not apply future or superseding approval to earlier as-of query; retain immutable prior edition resolution.

# Integration

~~~text
Edition chronology and approved calendar
   ↓
Budget edition effective chronology
   ↓
Budget history
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

recorded_at, effective_from and edition_id

# Testing

**Proposed; NotRun.** R2 change does not revise approved past R1 or its independent statement.
