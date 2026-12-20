<!-- Stable recurring activity registry; planned design only, no implementation claimed. -->

# Ownership

This file owns store original expected occurrence and current activity identity.

# Does not own

This file does not own executing scheduled work.

# Invariants

Scheduler restart preserves one original recurring occurrence, no extra entry.

# Integration

~~~text
Scoped series identity and occurrence date
   ↓
Stable recurring activity registry
   ↓
Workflow planning projection
~~~

# Scalability

Index by stable series and occurrence.

# Determinism

Pin calendar and revision rules.

# Resource safety

No rerun on duplicate registration.

# Errors

OccurrenceConflict.

# Serialization

Store exact occurrence, edition and trace provenance.

# Testing

**Proposed; NotRun.** Restart scheduler repeatedly and count one occurrence.
