<!-- Book-scoped worker identity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify stable worker references.

# Does not own

This file does not own authenticating a principal or assigning a worker.

# Invariants

Identical display names in different Books remain distinct; display name is not identity.

# Integration

~~~text
Authoritative worker and Book identity reference
   ↓
Book-scoped worker identity
   ↓
Workforce record lookup
~~~

# Scalability

Index by scoped IDs not names.

# Determinism

Freeze identity revision and scope.

# Resource safety

Do not expose cross-Book collision clues.

# Errors

ScopeMismatch and UnresolvedIdentity.

# Serialization

Record scoped stable ID and privacy-filtered label.

# Testing

**Proposed; NotRun.** Same name across Books yields distinct results with no cross-scope reads.
