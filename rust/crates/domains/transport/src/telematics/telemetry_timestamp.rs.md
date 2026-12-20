<!-- Original observation time and recorded time; planned design only, no implementation claimed. -->

# Ownership

This file owns normalize qualified temporal evidence only.

# Does not own

This file does not own providing route or movement guidance.

# Invariants

Late approved history does not replace latest valid observation; missing sample not normal.

# Integration

~~~text
Scoped source sequence and authoritative timestamp evidence
   ↓
Original observation time and recorded time
   ↓
Telemetry quality projections
~~~

# Scalability

Page bounded windows per installed epoch.

# Determinism

Separate event time and recorded cut.

# Resource safety

No unrelated precise location disclosure.

# Errors

AmbiguousTime, CoverageGap.

# Serialization

Retain original and normalized times with validity.

# Testing

**Proposed; NotRun.** Late valid event keeps previous latest view.
