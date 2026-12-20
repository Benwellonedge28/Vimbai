<!-- Approved source change metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns link exact scoped operation request and approval receipt.

# Does not own

This file does not own issuing change effect.

# Invariants

Approved A change doesn't qualify new active B merely from existing link.

# Integration

~~~text
Original change reference and current pointer
   ↓
Approved source change metadata
   ↓
Scope admission review
~~~

# Scalability

Resolve original IDs scoped by Book.

# Determinism

Use exact approval revision and digest.

# Resource safety

Don't clone stale approval as current allowed proof.

# Errors

ApprovalScopeMismatch.

# Serialization

Keep old/new scope references separately.

# Testing

**Proposed; NotRun.** Attempt change on B with A link, no effect.
