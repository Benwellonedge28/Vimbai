<!-- Idempotent occurrence admission; planned design only, no implementation claimed. -->

# Ownership

This file owns finding original scheduled task for a repeated authorized occurrence.

# Does not own

This file does not own calendar math or claiming task effect.

# Invariants

Exact replay resolves original admission and never creates another task; every new admission needs current authority.

# Integration

~~~text
Calendar occurrence and persisted scoped index
   ↓
Idempotent occurrence admission
   ↓
Scheduler
~~~

# Scalability

Use indexed lookup and paged catch-up.

# Determinism

Pin occurrence and schedule edition.

# Resource safety

Replaying is not new execution permission.

# Errors

ChangedOccurrence and AdmissionUnknown do not admit new work.

# Serialization

Store schedule, scoped occurrence and original admission ref.

# Testing

**Proposed; NotRun.** The same occurrence replayed after downtime yields one task.
