<!-- Keep fund and member allocation dimensions apart; planned design only, no implementation claimed. -->

# Ownership

This file owns keep fund and member allocation dimensions apart for FundId, MemberRef and qualified allocation links.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Fund receipt proves aggregate only, not member attribution

# Integration

~~~text
Scoped FundId, MemberRef and qualified allocation links
   ↓
Keep fund and member allocation dimensions apart
   ↓
Authorized fund allocation review
~~~

# Scalability

Use indexed scoped fund allocation reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior fund allocation and history.

# Serialization

Versioned scope, FundId, MemberRef and qualified allocation links, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD80 fund confirmation leaves explicit unassigned state if no MemberRef.
