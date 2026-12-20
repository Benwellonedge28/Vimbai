<!-- Recovery evidence trace; planned design only, no implementation claimed. -->

# Ownership

This file owns record allowed owner readback result vs restart attempt.

# Does not own

This file does not own publishing protected payload or retrying effect.

# Invariants

One original confirmed operation after reply loss can have multiple lookup attempts and one effect.

# Integration

~~~text
Current recovery epoch and original scoped receipt
   ↓
Recovery evidence trace
   ↓
Internal audit view
~~~

# Scalability

Track bounded observation history separately.

# Determinism

Preserve original cause and stable result ordering.

# Resource safety

Omit payload details from general traces.

# Errors

TraceScopeDenied, OutcomeUnknown.

# Serialization

Keep candidate, attempt and final qualified receipt refs.

# Testing

**Proposed; NotRun.** Repeated lookups yield many read traces but one effect.
