# schedules/schedule_period.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One period: its first day, the day the next one starts, whether it is whole, the day it is paid and the day its rate is fixed.

<!-- Schedule interval and stub projection; planned design only, no implementation claimed. -->

# Ownership

This file owns retaining exact original period boundaries and declared stub kind.

# Does not own

This file does not own changing policy for a financial instrument or treating display date as due authority.

# Invariants

Early/late stub remains independent of adjusted display dates. Do not silently widen period on exception.

# Integration

~~~text
Scoped recurrence, interval and explicit adjustment policy
   ↓
Schedule interval and stub projection
   ↓
Financial schedule projection
~~~

# Scalability

Stream qualified schedule intervals with bounded page size.

# Determinism

Pin interval boundaries, rule edition and ordering.

# Resource safety

Checked arithmetic; report incomplete coverage honestly.

# Errors

UnknownStubPolicy and InvalidRange differ.

# Serialization

Separate nominal interval, adjusted interval and stub tag.

# Testing

**Proposed; NotRun.** A shortened first period remains an EarlyStub after display date adjustment.
