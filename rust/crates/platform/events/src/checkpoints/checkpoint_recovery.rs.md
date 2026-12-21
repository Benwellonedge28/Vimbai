<!-- Original cursor restoration; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct qualified read position for authorized consumer.

# Does not own

This file does not own application or broadcast.

# Invariants

Authorized catch-up from existing cursor matches retained named rows; revoked scope cannot resume or infer existence.

# Integration

~~~text
Original cursor, coverage and current view grant
   ↓
Original cursor restoration
   ↓
Subscription read model
~~~

# Scalability

Page bounded retained event records.

# Determinism

Freeze stream cut and checkpoint edition.

# Resource safety

Recheck live scope before materializing rows.

# Errors

CursorRevoked, CoverageGap.

# Serialization

Bind cursor to authorized scope and exact retention basis.

# Testing

**Proposed; NotRun.** Disconnect then resume authorised once; revoke denies no metadata.
