<!-- Provider gap diagnostics; planned design only, no implementation claimed. -->

# Ownership

This file owns describing sequence coverage gaps without accepting disputed entries.

# Does not own

This file does not own inventing missing observations or qualifying a corrected price.

# Invariants

Sequence coverage and payload conflict remain distinct. A conflicted sequence does not advance a qualified continuity watermark.

# Integration

~~~text
Recorded provider sequence events and conflict states
   ↓
Provider gap diagnostics
   ↓
Operator reconciliation
~~~

# Scalability

Group ordered missing ranges with bounded pages.

# Determinism

Pin scope, provider epoch and last proved sequence.

# Resource safety

Expose no raw market data from a diagnostic view without authorization.

# Errors

UnknownBaseline, Gap and Conflict differ.

# Serialization

Store gap interval, scoped epoch and evidence refs.

# Testing

**Proposed; NotRun.** Divergent sequence 7 plus sequence 8 does not yield a newly qualified watermark spanning 7.
