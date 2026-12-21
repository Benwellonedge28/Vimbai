<!-- Scoped funding approval reference; planned design only, no implementation claimed. -->

# Ownership

This file owns binding approval evidence to the original funding proposal.

# Does not own

This file does not own approving borrowing, lender registration or transferring money.

# Invariants

A valid lender reference is not authorization. An approval issued for Book A cannot qualify B or an edited proposal.

# Integration

~~~text
Versioned proposal and owner approval
   ↓
Scoped funding approval reference
   ↓
Funding review
~~~

# Scalability

Read exact scoped references.

# Determinism

Pin intended action, Book and proposal revision.

# Resource safety

Suppress cross-Book references and do not send instructions.

# Errors

ApprovalMissing and ScopeMismatch are distinct.

# Serialization

Store proposal, lender and approval refs separately.

# Testing

**Proposed; NotRun.** Use same institution display name in Books A and B; A’s approval cannot qualify B.
