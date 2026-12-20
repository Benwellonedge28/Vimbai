<!-- Show evidence by exact member and source cut; planned design only, no implementation claimed. -->

# Ownership

This file owns show evidence by exact member and source cut for MemberId, observed receipt refs and expected payroll amount.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Do not substitute expected deduction for cash evidence

# Integration

~~~text
Scoped MemberId, observed receipt refs and expected payroll amount
   ↓
Show evidence by exact member and source cut
   ↓
Authorized contribution history review
~~~

# Scalability

Index scoped contribution history at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original contribution history state unchanged.

# Serialization

Versioned scope, MemberId, observed receipt refs and expected payroll amount, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD80 received versus USD100 expected retains USD20.
