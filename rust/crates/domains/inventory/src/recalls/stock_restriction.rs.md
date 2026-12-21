<!-- Selective recall restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify holds over applicable genealogy descendants.

# Does not own

This file does not own customer notice or product safety certification.

# Invariants

Hold a recalled lot and linked descendants without tainting unrelated same-product lots or releasing by delivery proof.

# Integration

~~~text
Authorized recall and lot relationships
   ↓
Selective recall restriction
   ↓
Inventory eligibility reads
~~~

# Scalability

Traverse bounded resumable scoped frontiers.

# Determinism

Pin graph revision and rule edition.

# Resource safety

Unresolved ancestry blocks affected eligibility only.

# Errors

UnknownLineage and InvalidRelease differ.

# Serialization

Store held scope, parent linkage and owner receipt.

# Testing

**Proposed; NotRun.** Check descendant hold and unrelated lot separately.
