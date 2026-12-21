<!-- Separate organizational membership record and Book grants; planned design only, no implementation claimed. -->

# Ownership

This file owns separate organizational membership record and book grants for MemberId, register revision and independent grant state.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

An equity registration is not a platform access event

# Integration

~~~text
Scoped MemberId, register revision and independent grant state
   ↓
Separate organizational membership record and Book grants
   ↓
Authorized member register review
~~~

# Scalability

Index scoped member register at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior member register unchanged.

# Serialization

Versioned scope, MemberId, register revision and independent grant state, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Proposed membership record never adds Book access.
