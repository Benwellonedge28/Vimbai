<!-- Keep conflicting fund-use rules unresolved; planned design only, no implementation claimed. -->

# Ownership

This file owns keep conflicting fund-use rules unresolved for RuleSetCut and conflict set for exact programme.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Do not use an unrestricted fallback for a disputed rule

# Integration

~~~text
Scoped RuleSetCut and conflict set for exact programme
   ↓
Keep conflicting fund-use rules unresolved
   ↓
Authorized conflicting conditions review
~~~

# Scalability

Index scoped conflicting conditions at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior conflicting conditions unchanged.

# Serialization

Versioned scope, RuleSetCut and conflict set for exact programme, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Programme B request cannot consume A restricted headroom.
