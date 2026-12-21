<!-- Bind original approval scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified decision evidence or mismatch.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Book A approval cannot be reused by B.

# Integration

~~~text
Delegation and exact approval reference
   ↓
Bind original approval scope
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.
