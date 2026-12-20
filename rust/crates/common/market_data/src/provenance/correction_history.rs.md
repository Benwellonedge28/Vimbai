<!-- As-of correction lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable predecessor and correction edges for observations.

# Does not own

This file does not own rewriting valuation or issuing quotes.

# Invariants

A later-recorded correction does not change a historical knowledge snapshot

# Integration

~~~text
Qualified original and correction evidence
   ↓
As-of correction lineage
   ↓
Historical observation reader
~~~

# Scalability

Page indexed revisions

# Determinism

Pin effective and recorded cutoffs

# Resource safety

Validate scope before resolving predecessor

# Errors

Orphan, ConflictingCorrection and UnavailableAtCutoff differ

# Serialization

Predecessor, correction and both times

# Testing

**Proposed; NotRun.** A Feb 1 correction effective Jan 29 does not change Jan 31 history.
