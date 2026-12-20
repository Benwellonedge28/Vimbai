<!-- Detect changed replay before effect; planned design only, no implementation claimed. -->

# Ownership

This file owns detect changed replay before effect for OperationId, scope and normalized intent digest.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Same identity with altered units conflicts instead of reapplying

# Integration

~~~text
Scoped OperationId, scope and normalized intent digest
   ↓
Detect changed replay before effect
   ↓
Authorized duplicate detection review
~~~

# Scalability

Index scoped duplicate detection at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior duplicate detection unchanged.

# Serialization

Versioned scope, OperationId, scope and normalized intent digest, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Replay exact admitted request resolves once.
