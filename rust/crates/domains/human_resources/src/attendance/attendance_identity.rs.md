<!-- Scoped attendance identity; planned design only, no implementation claimed. -->

# Ownership

This file owns identify observed attendance records.

# Does not own

This file does not own approving hours or wages.

# Invariants

Scheduled eight and approved seven use distinct evidence IDs even for same worker/day.

# Integration

~~~text
Schedule labels and attendance source refs
   ↓
Scoped attendance identity
   ↓
Attendance approval
~~~

# Scalability

Index by worker assignment and effective interval.

# Determinism

Freeze recorded and effective timestamps independently.

# Resource safety

Never overwrite approved data using schedule aliases.

# Errors

IdentityAmbiguous, ScopeMismatch.

# Serialization

Store exact source ID, worker assignment and scoped unit.

# Testing

**Proposed; NotRun.** Check scheduled vs approved records remain distinct.
