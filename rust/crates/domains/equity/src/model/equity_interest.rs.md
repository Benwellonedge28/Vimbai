<!-- Identify verified interest state; planned design only, no implementation claimed. -->

# Ownership

This file owns identify verified interest state for InterestId, ClassCut and observed register proof.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Proposed holder event does not create qualified interest

# Integration

~~~text
Scoped InterestId, ClassCut and observed register proof
   ↓
Identify verified interest state
   ↓
Authorized equity interest review
~~~

# Scalability

Index scoped equity interest at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior equity interest unchanged.

# Serialization

Versioned scope, InterestId, ClassCut and observed register proof, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Draft holder change remains visible only as proposed.
