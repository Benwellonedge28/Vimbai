<!-- Publication ID reuse conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying reuse of one scoped event ID against its prior stored publication.

# Does not own

This file does not own payload schema ownership or consumer processing.

# Invariants

Identical replay resolves original receipt; changed canonical payload under the same identity conflicts and is not relayed.

# Integration

~~~text
Publication admission and durable lookup
   ↓
Publication ID reuse conflict
   ↓
Publisher status
~~~

# Scalability

Index by scoped ID and bound reads.

# Determinism

Compare using stored encoding revision.

# Resource safety

Never retrieve another scope's data.

# Errors

Conflict and LookupUnavailable are not acceptance.

# Serialization

Carry scope, original event ID and evidence reference.

# Testing

**Proposed; NotRun.** Replay identical then changed payload; there is one durable event and no extra relay.
