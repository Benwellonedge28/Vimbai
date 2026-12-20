<!-- Separate economic interest and attached rights; planned design only, no implementation claimed. -->

# Ownership

This file owns separate economic interest and attached rights for InterestDefinitionRevision and independently classified rights.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No vote or consent inferred from interest alone

# Integration

~~~text
Scoped InterestDefinitionRevision and independently classified rights
   ↓
Separate economic interest and attached rights
   ↓
Authorized interest definition review
~~~

# Scalability

Index scoped interest definition at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior interest definition unchanged.

# Serialization

Versioned scope, InterestDefinitionRevision and independently classified rights, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Economic interest can coexist with reserved consent, no ordinary vote.
