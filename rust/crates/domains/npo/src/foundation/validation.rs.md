<!-- Check approval at current governance cut; planned design only, no implementation claimed. -->

# Ownership

This file owns check approval at current governance cut for DecisionScope, old BoardEdition and active grant.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Stale approval cannot authorize release under changed governance

# Integration

~~~text
Scoped DecisionScope, old BoardEdition and active grant
   ↓
Check approval at current governance cut
   ↓
Authorized validation review
~~~

# Scalability

Index scoped validation at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior validation unchanged.

# Serialization

Versioned scope, DecisionScope, old BoardEdition and active grant, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Replaying old signatory receipt produces no fund effect.
