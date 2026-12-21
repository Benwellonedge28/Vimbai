<!-- Stable treatment operation replay; planned design only, no implementation claimed. -->

# Ownership

This file owns binding an original scoped treatment record to its durable outcome.

# Does not own

This file does not own performing real-world treatment or granting permissions.

# Invariants

After lost acknowledgement, match original intent and qualified evidence rather than writing a second treatment record.

# Integration

~~~text
Scoped treatment intent and recovery lookup
   ↓
Stable treatment operation replay
   ↓
Treatment tracker
~~~

# Scalability

Index by scope and operation.

# Determinism

Pin semantic edition and original intent.

# Resource safety

Do not treat unknown commit as failure or repeat authorization.

# Errors

OutcomeUnknown and DuplicateConflict differ from replay.

# Serialization

Store operation, semantic version and evidence ref.

# Testing

**Proposed; NotRun.** After durable treatment record then dropped acknowledgement, one retry retrieves the original.
