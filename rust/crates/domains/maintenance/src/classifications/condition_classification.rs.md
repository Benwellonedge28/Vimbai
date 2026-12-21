<!-- Classify administrative condition records; planned design only, no implementation claimed. -->

# Ownership

This file owns Associate owner condition statuses with qualifying observation provenance.

# Does not own

This file does not own Equipment control or diagnosis.

# Invariants

Stale data cannot become confirmed by same label as active status

# Integration

~~~text
Observation and published classification
   ↓
Classify administrative condition records
   ↓
Work record view
~~~

# Scalability

Batch scoped status lookups

# Determinism

Version code interpretation

# Resource safety

Store original observed state intact

# Errors

Unknown code preserved without default

# Serialization

Code, edition and evidence cut

# Testing

**Proposed; NotRun.** Stale high reading remains unqualified
