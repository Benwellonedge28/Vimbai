<!-- Keep exclusions at applicable scoped terms revision; planned design only, no implementation claimed. -->

# Ownership

This file owns keep exclusions at applicable scoped terms revision for TermsRef, exclusion evidence and assessment status.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Missing exclusion evidence not guessed

# Integration

~~~text
Scoped TermsRef, exclusion evidence and assessment status
   ↓
Keep exclusions at applicable scoped terms revision
   ↓
Authorized exclusion assessment review
~~~

# Scalability

Index scoped exclusion assessment at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original exclusion assessment state unchanged.

# Serialization

Versioned scope, TermsRef, exclusion evidence and assessment status, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unqualified quote cannot show confirmed coverage.
