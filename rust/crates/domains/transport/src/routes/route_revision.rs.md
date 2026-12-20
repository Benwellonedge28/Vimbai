<!-- Immutable route edition retains ordered stop occurrences; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned ordered route and directed segment provenance.

# Does not own

This file does not own vehicle operations or inventing reverse geography.

# Invariants

Pin assigned trips to an approved successor or original edition as appropriate. Repeated stops have distinct occurrence identities. Unprovided reverse direction and unknown segment distance stay unknown; new approved edition applies only to future eligible assignments.

# Integration

~~~text
Approved route and directed occurrences
   ↓
Immutable route edition retains ordered stop occurrences
   ↓
Timetable and history
~~~

# Scalability

Read complete ordered sequence under stable cut.

# Determinism

Pin effective interval, direction and predecessor.

# Resource safety

Reject missing evidence and preserve old references.

# Errors

MissingOccurrence, DirectionUnverified, RevisionConflict.

# Serialization

Route/edition and occurrence IDs plus directed link/coverage.

# Testing

**Proposed; NotRun.** A→B→A has two A occurrences. New route excluding B does not rewrite an existing trip.
