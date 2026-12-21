<!-- Separate historical paid label from verified status; planned design only, no implementation claimed. -->

# Ownership

This file owns separate historical paid label from verified status for StatusRevision, legacy label and owner evidence refs.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

A paid label does not become verified receipt or posted result

# Integration

~~~text
Scoped StatusRevision, legacy label and owner evidence refs
   ↓
Separate historical paid label from verified status
   ↓
Authorized status review
~~~

# Scalability

Index scoped status at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior status unchanged.

# Serialization

Versioned scope, StatusRevision, legacy label and owner evidence refs, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** USD100 legacy paid and USD60 proven leaves USD40 unsettled.
