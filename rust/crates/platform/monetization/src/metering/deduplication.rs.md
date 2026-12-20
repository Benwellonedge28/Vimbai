<!-- Scoped metered usage deduplication; planned design only, no implementation claimed. -->

# Ownership

This file owns ownership of duplicate observation classification for metered events.

# Does not own

This file does not own pricing usage or restricting authorized local exports.

# Invariants

Two clients describing the same logical scoped event cannot count twice. Conflicting duplicates do not count as fresh usage.

# Integration

~~~text
Meter events and original receipt index
   ↓
Scoped metered usage deduplication
   ↓
Usage aggregation
~~~

# Scalability

Use scoped IDs and bounded receipt lookups.

# Determinism

Compare against the recorded semantic version.

# Resource safety

Do not delete originals when applying resource budgets.

# Errors

Conflict differs from exact replay or unavailable original.

# Serialization

Carry meter, Book, event key, canonical usage and receipt reference.

# Testing

**Proposed; NotRun.** Report the same event from two clients and count once; managed quota does not disable local export.
