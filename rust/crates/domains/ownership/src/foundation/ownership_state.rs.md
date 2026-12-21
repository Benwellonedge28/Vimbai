<!-- Represent provisional and committed ownership separately; planned design only, no implementation claimed. -->

# Ownership

This file owns represent provisional and committed ownership separately for ScopedEdition, OperationId and durable outcome reference.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Offline draft cannot change authoritative title before admission

# Integration

~~~text
Scoped ScopedEdition, OperationId and durable outcome reference
   ↓
Represent provisional and committed ownership separately
   ↓
Authorized ownership state review
~~~

# Scalability

Index scoped ownership state at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior ownership state unchanged.

# Serialization

Versioned scope, ScopedEdition, OperationId and durable outcome reference, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Authority revoked before reconnect leaves proposed units intact.
