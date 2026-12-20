<!-- Bind custody roles to confirmed pool record; planned design only, no implementation claimed. -->

# Ownership

This file owns bind custody roles to confirmed pool record for CustodianRef, approved custody edition and pool scope.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Custody evidence does not confer title or payment authority

# Integration

~~~text
Scoped CustodianRef, approved custody edition and pool scope
   ↓
Bind custody roles to confirmed pool record
   ↓
Authorized custodian reference review
~~~

# Scalability

Index scoped custodian reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior custodian reference unchanged.

# Serialization

Versioned scope, CustodianRef, approved custody edition and pool scope, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Custody confirmation of 60 does not choose holders for remaining 15.
