<!-- Preserve source registry identity on cutover; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve source registry identity on cutover for SourceRegistryId, original issuer/class row and digest.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No exact target qualification if stable issuer maps wrong

# Integration

~~~text
Scoped SourceRegistryId, original issuer/class row and digest
   ↓
Preserve source registry identity on cutover
   ↓
Authorized external registry reference review
~~~

# Scalability

Index scoped external registry reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior external registry reference unchanged.

# Serialization

Versioned scope, SourceRegistryId, original issuer/class row and digest, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Equal counts and units with wrong issuer fail import.
