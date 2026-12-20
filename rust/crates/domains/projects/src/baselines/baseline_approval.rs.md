<!-- Exact approved baseline edition; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval evidence to exact version.

# Does not own

This file does not own activating competing baseline implicitly.

# Invariants

Scope A approval cannot qualify stale B after independent active revision wins.

# Integration

~~~text
Versioned proposal and scoped approval
   ↓
Exact approved baseline edition
   ↓
Baseline activation gate
~~~

# Scalability

Resolve owner proofs by scoped revision.

# Determinism

Pin digest, source pointer and effective cut.

# Resource safety

Reject stale approval before any active write.

# Errors

ApprovalStale, ScopeMismatch.

# Serialization

Store baseline and approval owner refs.

# Testing

**Proposed; NotRun.** Race new approval and preserve old valid history.
