<!-- Keep rational interest without rounding title; planned design only, no implementation claimed. -->

# Ownership

This file owns keep rational interest without rounding title for InterestRef, rational share and qualifying cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Use exact rational under approved policy and no control inference

# Integration

~~~text
Scoped InterestRef, rational share and qualifying cut
   ↓
Keep rational interest without rounding title
   ↓
Authorized fractional interest review
~~~

# Scalability

Index scoped fractional interest at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior fractional interest unchanged.

# Serialization

Versioned scope, InterestRef, rational share and qualifying cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** One-half by one-half remains one-quarter exact.
