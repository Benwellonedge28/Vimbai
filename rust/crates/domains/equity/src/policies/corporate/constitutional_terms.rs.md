<!-- Pin governing term version; planned design only, no implementation claimed. -->

# Ownership

This file owns pin governing term version for IssuerId, TermsEdition and source evidence.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Terms do not assign verified holders or grant access

# Integration

~~~text
Scoped IssuerId, TermsEdition and source evidence
   ↓
Pin governing term version
   ↓
Authorized constitutional terms review
~~~

# Scalability

Index scoped constitutional terms by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous constitutional terms state.

# Serialization

Versioned scope, IssuerId, TermsEdition and source evidence, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Draft certificate with valid terms still does not add issued shares.
