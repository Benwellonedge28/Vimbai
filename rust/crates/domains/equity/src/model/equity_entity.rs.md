<!-- Qualify owning entity independently; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify owning entity independently for IssuerId, source registry reference and version.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Display labels cannot locate a different entity's equity

# Integration

~~~text
Scoped IssuerId, source registry reference and version
   ↓
Qualify owning entity independently
   ↓
Authorized equity entity review
~~~

# Scalability

Index scoped equity entity at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior equity entity unchanged.

# Serialization

Versioned scope, IssuerId, source registry reference and version, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Same total with swapped issuer binding fails verification.
