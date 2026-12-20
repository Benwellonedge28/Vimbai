<!-- Src Schedules module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named schedules module interfaces, including `arrival_schedule.rs`, `departure_schedule.rs`, `holiday_schedule.rs`, `schedule.rs`, `schedule_exception.rs`, `schedule_frequency.rs`, `schedule_registry.rs`, `schedule_revision.rs`, `seasonal_schedule.rs`, `service_calendar_binding.rs`, `timetable.rs`. The pinned owner design declares `src/schedules/mod.rs` at line 866.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `arrival_schedule.rs`, `departure_schedule.rs`, `holiday_schedule.rs`, `planning`, `schedule.rs`, `schedule_exception.rs`, `schedule_frequency.rs`, `schedule_registry.rs`, `schedule_revision.rs`, `seasonal_schedule.rs`, `service_calendar_binding.rs`, `timetable.rs`, `validation`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `arrival_schedule.rs`, `departure_schedule.rs`, `holiday_schedule.rs`, `schedule.rs`, `schedule_exception.rs`, `schedule_frequency.rs`, `schedule_registry.rs`, `schedule_revision.rs`, `seasonal_schedule.rs`, `service_calendar_binding.rs`, `timetable.rs`. Importing the group dispatches no work.

# Integration

~~~text
service calendar, planner and authorized publisher
   ↓
Src Schedules module boundary
   ↓
timetable and dispatch readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by UTC instant, occurrence key and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for schedule edition, local service day, offset, occurrence and publication receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Civil dates and publication. Construct a timetable using a jurisdiction-neutral fixture with an offset transition, one duplicated wall time resolved by declared offset, and a same-day cancellation. Compare identical builds independent of record arrival order. Publication is bound to a committed edition; an unpublished altered timetable never replaces it in public read. In a synthetic composition fixture, import each previously qualified child (`arrival_schedule.rs`, `departure_schedule.rs`, `holiday_schedule.rs`, `schedule.rs`, `schedule_exception.rs`, `schedule_frequency.rs`, `schedule_registry.rs`, `schedule_revision.rs`, `seasonal_schedule.rs`, `service_calendar_binding.rs`, `timetable.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
