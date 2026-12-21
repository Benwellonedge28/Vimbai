<!-- Reproduce lifecycle sequence at recorded cut; planned design only, no implementation claimed. -->

# Ownership

This file owns reproduce lifecycle sequence at recorded cut for AssetId, OrderedEventRefs and recorded cutoff.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Retain original event identity throughout corrections

# Integration

~~~text
Scoped AssetId, OrderedEventRefs and recorded cutoff
   ↓
Reproduce lifecycle sequence at recorded cut
   ↓
Authorized lifecycle history view
~~~

# Scalability

Index scoped lifecycle history and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous lifecycle history unchanged.

# Serialization

Versioned scope, AssetId, OrderedEventRefs and recorded cutoff, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** A run with lost reply contributes one visible outcome.
