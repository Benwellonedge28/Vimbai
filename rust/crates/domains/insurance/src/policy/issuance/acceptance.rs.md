<!-- Distinguish accepted quotation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish accepted quotation reference for QuoteId, accepted record and scope.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Acceptance evidence alone does not create confirmed binding

# Integration

~~~text
Scoped QuoteId, accepted record and scope
   ↓
Distinguish accepted quotation reference
   ↓
Authorized acceptance review
~~~

# Scalability

Index scoped acceptance at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original acceptance state unchanged.

# Serialization

Versioned scope, QuoteId, accepted record and scope, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 accepted offer stays distinct from bound policy.
