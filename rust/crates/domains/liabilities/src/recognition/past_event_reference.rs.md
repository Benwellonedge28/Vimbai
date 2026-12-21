<!-- Tie obligation to originating service event; planned design only, no implementation claimed. -->

# Ownership

This file owns tie obligation to originating service event for AcceptedServiceRef, supplier scope and recorded cut.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Invoice amount alone cannot create or duplicate the original event

# Integration

~~~text
Scoped AcceptedServiceRef, supplier scope and recorded cut
   ↓
Tie obligation to originating service event
   ↓
Authorized past event reference view
~~~

# Scalability

Index scoped past event reference and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous past event reference unchanged.

# Serialization

Versioned scope, AcceptedServiceRef, supplier scope and recorded cut, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD80 invoice tied to qualified USD100 original service.
