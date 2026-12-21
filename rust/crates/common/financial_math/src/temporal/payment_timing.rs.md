<!-- Period payment timing; planned design only, no implementation claimed. -->

# Ownership

This file owns the temporal position of mathematically scheduled flows.

# Does not own

This file does not own business day policy or evidence that a payment occurred.

# Invariants

Beginning/end placement is explicit; a calendar adjustment requires an injected convention and preserves original scheduled date.

# Integration

~~~text
Qualified schedule terms
   ↓
Period payment timing
   ↓
Amortisation evaluator
~~~

# Scalability

Evaluate periods incrementally without fixed schedule length.

# Determinism

Resolve placements using immutable calendar edition and explicit anchors.

# Resource safety

Avoid timeline materialization; halt on ambiguous ordering.

# Errors

MissingTiming, ConflictingDates and CalendarUnavailable stay separate.

# Serialization

Store timing enum, schedule date, effective date and calendar reference.

# Testing

**Proposed; NotRun.** Compare positive-rate beginning- and end-of-period schedules for distinct results; verify unconfigured holidays do not shift dates.
