<!-- Distinguish consent and ordinary vote terms; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish consent and ordinary vote terms for RightType, InterestClass and governing terms revision.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

One kind of right cannot be inferred from denial of another

# Integration

~~~text
Scoped RightType, InterestClass and governing terms revision
   ↓
Distinguish consent and ordinary vote terms
   ↓
Authorized rights definition review
~~~

# Scalability

Index scoped rights definition at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior rights definition unchanged.

# Serialization

Versioned scope, RightType, InterestClass and governing terms revision, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** No ordinary vote does not cancel reserved-matter consent.
