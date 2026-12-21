<!-- Separate disposal calculation from proceeds; planned design only, no implementation claimed. -->

# Ownership

This file owns separate disposal calculation from proceeds for AssetCarryingCut and candidate consideration.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

A numeric gain or loss cannot certify received cash or posting

# Integration

~~~text
Scoped AssetCarryingCut and candidate consideration
   ↓
Separate disposal calculation from proceeds
   ↓
Authorized gain loss view
~~~

# Scalability

Use bounded pages and a scoped gain loss index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original gain loss unchanged.

# Serialization

Versioned scope, AssetCarryingCut and candidate consideration, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD300 quote does not qualify realized proceeds.
