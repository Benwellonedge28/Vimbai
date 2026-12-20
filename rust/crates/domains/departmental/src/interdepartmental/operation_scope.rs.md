<!-- Scoped acceptance not equal digits; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve internal service purpose and participant bounds.

# Does not own

This file does not own settling/creating journal from approved amount.

# Invariants

Six accepted × USD2.50 supports USD15 draft only; cross-Book equal values invalid.

# Integration

~~~text
Authorized Book, parties, accepted units and verified rate
   ↓
Scoped acceptance not equal digits
   ↓
Internal charge qualification
~~~

# Scalability

Batch exact line scopes.

# Determinism

Pin workflow decision and receipt editions.

# Resource safety

No promotion from different scope or draft posting.

# Errors

ScopeMismatch, PostingUnverified.

# Serialization

Encode scope and exact owner evidence roles.

# Testing

**Proposed; NotRun.** Cross-Book USD15 doesn't qualify current Book.
