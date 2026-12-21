<!-- Resolve same-name people by scoped stable reference; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve same-name people by scoped stable reference for PersonRef, identity owner and issuer scope.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Profile name does not allocate title or grant Book access

# Integration

~~~text
Scoped PersonRef, identity owner and issuer scope
   ↓
Resolve same-name people by scoped stable reference
   ↓
Authorized person reference review
~~~

# Scalability

Index scoped person reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior person reference unchanged.

# Serialization

Versioned scope, PersonRef, identity owner and issuer scope, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Two same-name holders preserve separate register keys.
