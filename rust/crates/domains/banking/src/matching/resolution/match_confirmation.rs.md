<!-- Consume exact existing accepted match capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Owner confirmation.

# Does not own

This file does not own Posting or bank movement.

# Invariants

One qualified expected-version transition per source slice.

# Integration

~~~text
Approval and candidates
   ↓
Consume exact existing accepted match capacity
   ↓
Match owner
~~~

# Scalability

Index exact slices.

# Determinism

Pin digest and versions.

# Resource safety

No replay reassignment.

# Errors

AlreadyMatched.

# Serialization

Original confirmation and row IDs.

# Testing

**Proposed; NotRun.** Duplicate confirmed USD30 cannot consume twice.
