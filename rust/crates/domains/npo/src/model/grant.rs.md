<!-- Track grant source and restriction together; planned design only, no implementation claimed. -->

# Ownership

This file owns track grant source and restriction together for GrantRef, FundId and permission-purpose edition.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Do not infer availability outside named programme

# Integration

~~~text
Scoped GrantRef, FundId and permission-purpose edition
   ↓
Track grant source and restriction together
   ↓
Authorized grant review
~~~

# Scalability

Index scoped grant at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior grant unchanged.

# Serialization

Versioned scope, GrantRef, FundId and permission-purpose edition, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Programme B cannot draw unused A headroom.
