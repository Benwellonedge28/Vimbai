<!-- Keep active status apart from settlement totals; planned design only, no implementation claimed. -->

# Ownership

This file owns keep active status apart from settlement totals for SchemeMemberCut and contribution receipt status.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Active membership cannot verify payment

# Integration

~~~text
Scoped SchemeMemberCut and contribution receipt status
   ↓
Keep active status apart from settlement totals
   ↓
Authorized active review
~~~

# Scalability

Index scoped active at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original active state unchanged.

# Serialization

Versioned scope, SchemeMemberCut and contribution receipt status, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 deducted, USD80 received and USD20 outstanding.
