<!-- Historical projection watermark; planned design only, no implementation claimed. -->

# Ownership

This file owns bind view to exact witnessed causal checkpoint.

# Does not own

This file does not own advancing watermark from arrivals alone.

# Invariants

Stable watermark17 remains when event19 arrives before18; missing predecessor blocks progress.

# Integration

~~~text
Scoped historical state and causal event index
   ↓
Historical projection watermark
   ↓
Department query projection
~~~

# Scalability

Read qualified windows with bounded page.

# Determinism

Index epoch and verified checkpoint.

# Resource safety

Unknown gap cannot look complete.

# Errors

CausalGap, SnapshotUnavailable.

# Serialization

Retain visible watermark and pending event identities.

# Testing

**Proposed; NotRun.** With 19 only, original projection still 10 requested/7 delivered/6 accepted.
