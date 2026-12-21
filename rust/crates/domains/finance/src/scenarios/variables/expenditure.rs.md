<!-- Represent expense sensitivity; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed modeled expense change.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

A percentage change applies only to its declared base.

# Integration

~~~text
Cost category, unit driver and start
   ↓
Represent expense sensitivity
   ↓
Authorized advisory and original-record evidence readers
~~~

# Scalability

Page scoped inputs at a pinned cut; separate coverage from returned count.

# Determinism

Pin typed roles, owner revision, scope and input evidence; preserve original history.

# Resource safety

Bound retained inputs and computation by authorized resource budgets; return no qualified result from partial coverage.

# Errors

ScopeMismatch, InvalidEvidence, EvidenceIncomplete or SourceRevisionConflict.

# Serialization

Preserve typed Money, relationships, coverage, and qualifiers without fuzzy name matching.

# Testing

**Proposed; NotRun.** Equal results with different cost coverage must not be treated as the same qualified output. Module-specific invariant: A percentage change applies only to its declared base.
