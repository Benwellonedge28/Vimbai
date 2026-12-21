<!-- Keep predecessor invoice readable; planned design only, no implementation claimed. -->

# Ownership

This file owns Linked replacement artifact status.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Generated replacement is no authorization to edit original.

# Integration

~~~text
Qualified replacement scope and independent issue state
   ↓
Keep predecessor invoice readable
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement.
