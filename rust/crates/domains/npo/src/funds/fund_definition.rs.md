<!-- Freeze fund permitted programme and currency; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze fund permitted programme and currency for FundId, currency and linked purpose version.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Fund definition is not money receipt or commitment outcome

# Integration

~~~text
Scoped FundId, currency and linked purpose version
   ↓
Freeze fund permitted programme and currency
   ↓
Authorized fund definition review
~~~

# Scalability

Index scoped fund definition at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior fund definition unchanged.

# Serialization

Versioned scope, FundId, currency and linked purpose version, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** USD100 verified restricted amount remains available only for A subject to commitments.
