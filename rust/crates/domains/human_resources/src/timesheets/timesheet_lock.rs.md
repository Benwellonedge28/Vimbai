<!-- Closed-cut timesheet continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns prevent silent replacement of previously approved source.

# Does not own

This file does not own reopening Payroll automatically.

# Invariants

24→26 after close preserves original 24 and USD240; new 2h routed as correction request evidence.

# Integration

~~~text
Approved closed-cut reference and later correction
   ↓
Closed-cut timesheet continuity
   ↓
Time cutover review
~~~

# Scalability

Read historical exact snapshots.

# Determinism

Use explicit locked cut and original revision.

# Resource safety

No newest-state fallback.

# Errors

HistoricalCutLocked.

# Serialization

Retain original source and correction refs.

# Testing

**Proposed; NotRun.** Verify prior data unchanged under late +2.
