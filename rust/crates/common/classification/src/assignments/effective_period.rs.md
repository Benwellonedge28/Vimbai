## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Period`: the days an assignment holds, half open, from its first day to the day it ends.

<!-- Historical classification assignment validity; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluating whether an immutable assignment applies at a requested valid-time and knowledge-time cut.

# Does not own

This file does not own reclassifying history or changing scheme values.

# Invariants

A local rename in a later edition has no effect on earlier closed reports and does not alter other tenants.

# Integration

~~~text
Scoped approved assignment and request cutoff
   ↓
Historical classification assignment validity
   ↓
Historical classifier
~~~

# Scalability

Index exact temporal intervals with bounded reads.

# Determinism

Pin both time axes and scheme edition.

# Resource safety

Do not substitute current assignments for historical unavailable evidence.

# Errors

OutsidePeriod, NotYetKnown and SourceUnavailable differ.

# Serialization

Store effective/recorded timestamps and assignment/book refs.

# Testing

**Proposed; NotRun.** A report frozen before local rename keeps original approved assignment.
