<!-- Frozen market snapshot manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns listing exact included observation references and coverage cutoffs.

# Does not own

This file does not own rewriting records or authorizing new data feeds.

# Invariants

The manifest pins original active editions and does not grow after publication. Late corrections appear only in a new manifest.

# Integration

~~~text
Qualified snapshot references and requested cutoff
   ↓
Frozen market snapshot manifest
   ↓
Snapshot readers
~~~

# Scalability

Stream bounded manifest pages with qualified continuations.

# Determinism

Pin observation and knowledge cutoffs separately.

# Resource safety

Reference only authorized source editions.

# Errors

MissingReference and CoverageIncomplete differ.

# Serialization

Store scope, observation and knowledge cutoffs plus sorted IDs.

# Testing

**Proposed; NotRun.** A Feb 1 correction effective Jan 29 is absent from the frozen Jan 31 manifest.
