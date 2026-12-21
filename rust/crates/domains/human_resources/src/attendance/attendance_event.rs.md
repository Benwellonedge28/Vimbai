<!-- Raw attendance event lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns admit scoped observed event with immutable timing.

# Does not own

This file does not own approving hours or pay.

# Invariants

An event references observed time only; planned eight doesn't change seven approved.

# Integration

~~~text
Scoped observation and source clock
   ↓
Raw attendance event lineage
   ↓
Attendance record reader
~~~

# Scalability

Page source epochs independently.

# Determinism

Pin effective and recorded time separately.

# Resource safety

Never infer approval from capture.

# Errors

ObservationUnverified.

# Serialization

Store original event ID, time and owner scope.

# Testing

**Proposed; NotRun.** Capture event with no approval; payroll input unchanged.
