<!-- Recover original event identity; planned design only, no implementation claimed. -->

# Ownership

This file owns recover original event identity for EventId, recorded cut and receipt digest.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Duplicate response cannot append a second issued event

# Integration

~~~text
Scoped EventId, recorded cut and receipt digest
   ↓
Recover original event identity
   ↓
Authorized equity event review
~~~

# Scalability

Index scoped equity event at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior equity event unchanged.

# Serialization

Versioned scope, EventId, recorded cut and receipt digest, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Retry returns one original 60-unit event.
