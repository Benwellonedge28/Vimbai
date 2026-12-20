<!-- Qualify each consent independently of title event; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify each consent independently of title event for ConsentRef, action scope and owner edition.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Consent does not enact change or prove settlement

# Integration

~~~text
Scoped ConsentRef, action scope and owner edition
   ↓
Qualify each consent independently of title event
   ↓
Authorized consent rights review
~~~

# Scalability

Index scoped consent rights by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous consent rights state.

# Serialization

Versioned scope, ConsentRef, action scope and owner edition, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Reserved consent is valid even when ordinary voting unavailable.
