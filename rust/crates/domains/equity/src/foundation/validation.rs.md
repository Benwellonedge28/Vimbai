<!-- Validate equity input before admission; planned design only, no implementation claimed. -->

# Ownership

This file owns validate equity input before admission for DraftRef, authoritative register status and issuer scope.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Draft evidence remains distinguishable from confirmation

# Integration

~~~text
Scoped DraftRef, authoritative register status and issuer scope
   ↓
Validate equity input before admission
   ↓
Authorized validation review
~~~

# Scalability

Index scoped validation at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior validation unchanged.

# Serialization

Versioned scope, DraftRef, authoritative register status and issuer scope, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Draft certificate never qualifies outstanding share count.
