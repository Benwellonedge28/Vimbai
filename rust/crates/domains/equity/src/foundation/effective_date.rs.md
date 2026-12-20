<!-- Preserve declared and recorded dates; planned design only, no implementation claimed. -->

# Ownership

This file owns distinct equity action effective and evidence recording dates.

# Does not own

This file does not own Accounting period choice.

# Invariants

A report can include a declared action without receipt at its recorded cut

# Integration

~~~text
Approved corporate action
   ↓
Preserve declared and recorded dates
   ↓
Equity reports
~~~

# Scalability

Page date projections by issuer and cut

# Determinism

Explicit calendar revision and monotonic recorded sequence

# Resource safety

Normalize approved date formats without overwriting source

# Errors

DateBasisMissing labels unresolved cut

# Serialization

EffectiveDate, RecordedSequence and CalendarRevision

# Testing

**Proposed; NotRun.** Declaration appeared before posting; frozen previous report shows no post.
