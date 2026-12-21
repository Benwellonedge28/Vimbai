<!-- Separate identity context from board power; planned design only, no implementation claimed. -->

# Ownership

This file owns separate identity context from board power for OrganisationId, BoardEdition and ActorScope.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

An organisation association alone cannot sign fund release

# Integration

~~~text
Scoped OrganisationId, BoardEdition and ActorScope
   ↓
Separate identity context from board power
   ↓
Authorized organisation context review
~~~

# Scalability

Index scoped organisation context at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior organisation context unchanged.

# Serialization

Versioned scope, OrganisationId, BoardEdition and ActorScope, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Former signatory at new edition is refused.
