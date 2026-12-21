<!-- Cache telemetry coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns annotating scoped lookup counts with coverage.

# Does not own

This file does not own inferring business activity or incidents.

# Invariants

Zero from complete coverage differs from missing telemetry.

# Integration

~~~text
Scoped counters and capture coverage
   ↓
Cache telemetry coverage
   ↓
Operator dashboard
~~~

# Scalability

Fold bounded metric dimensions, not per-key telemetry.

# Determinism

Pin window and sampling policy.

# Resource safety

Keep keys and contents out of telemetry.

# Errors

UnknownCoverage and WindowUnavailable differ.

# Serialization

Record time window, counter units and coverage.

# Testing

**Proposed; NotRun.** An outage with no hit observations shows unknown; full capture with no hits shows zero.
