<!-- Delayed observation coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns classify quality and chronological coverage of existing observations.

# Does not own

This file does not own controlling movement or exposing device coordinates.

# Invariants

Late qualified reading is historical, not latest; missing samples are gap rather than zero or normal.

# Integration

~~~text
Scoped observations and source epoch
   ↓
Delayed observation coverage
   ↓
Private operational reporting
~~~

# Scalability

Partition by source with bounded chronological views.

# Determinism

Pin observation vs recorded timestamps.

# Resource safety

Prevent other-Book precise location disclosure.

# Errors

CoverageGap and SourceConflict.

# Serialization

Store typed gaps and permitted refs.

# Testing

**Proposed; NotRun.** Inject delayed sample and confirm latest unchanged.
