<!-- Compare shareholder register at named cut; planned design only, no implementation claimed. -->

# Ownership

This file owns compare shareholder register at named cut for IssuerRegisterCut and stable holder row map.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Same class units with changed holder bindings blocks acceptance

# Integration

~~~text
Scoped IssuerRegisterCut and stable holder row map
   ↓
Compare shareholder register at named cut
   ↓
Authorized shareholder register review
~~~

# Scalability

Index scoped shareholder register at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior shareholder register unchanged.

# Serialization

Versioned scope, IssuerRegisterCut and stable holder row map, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Swapped holder positions refuse cutover with history intact.
