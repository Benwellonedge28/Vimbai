<!-- Read renewal eligibility as nonbinding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns read renewal eligibility as nonbinding evidence for PolicyCut, review criteria and evidence state.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Eligibility does not extend coverage

# Integration

~~~text
Scoped PolicyCut, review criteria and evidence state
   ↓
Read renewal eligibility as nonbinding evidence
   ↓
Authorized renewal eligibility review
~~~

# Scalability

Index scoped renewal eligibility at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original renewal eligibility state unchanged.

# Serialization

Versioned scope, PolicyCut, review criteria and evidence state, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Renewal candidate with no accepted bind remains unconfirmed.
