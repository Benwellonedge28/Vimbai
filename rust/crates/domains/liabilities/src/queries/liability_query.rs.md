<!-- Read exact Book liability state and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns read exact book liability state and scope for BookId, LiabilityId and evidence edition.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Foreign organization ref cannot retrieve independent record

# Integration

~~~text
Scoped BookId, LiabilityId and evidence edition
   ↓
Read exact Book liability state and scope
   ↓
Authorized liability query review
~~~

# Scalability

Page scoped liability query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous liability query unchanged.

# Serialization

Versioned scope, BookId, LiabilityId and evidence edition, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** L1 remains visible only in correct Book with qualified state.
