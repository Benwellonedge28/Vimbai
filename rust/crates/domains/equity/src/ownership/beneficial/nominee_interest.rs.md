<!-- Preserve nominee and holder distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve nominee and holder distinction for NomineeRef, supported holder relationship and issuer cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Never replace verified actor with same-name nominee

# Integration

~~~text
Scoped NomineeRef, supported holder relationship and issuer cut
   ↓
Preserve nominee and holder distinction
   ↓
Authorized nominee interest review
~~~

# Scalability

Index scoped nominee interest at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior nominee interest unchanged.

# Serialization

Versioned scope, NomineeRef, supported holder relationship and issuer cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Equal units after changing nominee mapping fails migration.
