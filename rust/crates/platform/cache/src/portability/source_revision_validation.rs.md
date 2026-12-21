<!-- Imported cache origin eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying a seed entry against current owner source revision.

# Does not own

This file does not own retiring source editions or changing source data.

# Invariants

Archive integrity does not make an obsolete source fresh. Reject or quarantine retired policy entries.

# Integration

~~~text
Verified seed manifest and source lookup
   ↓
Imported cache origin eligibility
   ↓
Cache seed admission
~~~

# Scalability

Validate by page.

# Determinism

Pin imported revision and recorded eligibility.

# Resource safety

Discard only derived copies without business writes.

# Errors

SourceRetired and QualificationUnavailable differ.

# Serialization

Record source edition, scoped key and eligibility outcome.

# Testing

**Proposed; NotRun.** Valid archive linked to retired source cannot rewarm as fresh.
