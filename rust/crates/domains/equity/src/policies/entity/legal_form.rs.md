<!-- Record administrator classification as evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns record administrator classification as evidence for EntityRef, scope and effective LegalFormRef.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Classification does not create membership or prove title

# Integration

~~~text
Scoped EntityRef, scope and effective LegalFormRef
   ↓
Record administrator classification as evidence
   ↓
Authorized legal form review
~~~

# Scalability

Index scoped legal form by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous legal form state.

# Serialization

Versioned scope, EntityRef, scope and effective LegalFormRef, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Draft certificate not qualified by entity form.
