<!-- Bind instrument identity to issuer class; planned design only, no implementation claimed. -->

# Ownership

This file owns bind instrument identity to issuer class for InstrumentRef, IssuerId and ClassEdition.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Class label reuse cannot change registered object identity

# Integration

~~~text
Scoped InstrumentRef, IssuerId and ClassEdition
   ↓
Bind instrument identity to issuer class
   ↓
Authorized instrument reference review
~~~

# Scalability

Index scoped instrument reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior instrument reference unchanged.

# Serialization

Versioned scope, InstrumentRef, IssuerId and ClassEdition, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Independent issuers both retain their tenured class references.
