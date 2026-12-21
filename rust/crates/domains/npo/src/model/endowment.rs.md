<!-- Preserve immutable fund restriction lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve immutable fund restriction lineage for EndowmentRef, principal restriction and recorded edition.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Unexplained changes to restriction cannot qualify migrated fund

# Integration

~~~text
Scoped EndowmentRef, principal restriction and recorded edition
   ↓
Preserve immutable fund restriction lineage
   ↓
Authorized endowment review
~~~

# Scalability

Index scoped endowment at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior endowment unchanged.

# Serialization

Versioned scope, EndowmentRef, principal restriction and recorded edition, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Same totals after altered restriction still fail.
