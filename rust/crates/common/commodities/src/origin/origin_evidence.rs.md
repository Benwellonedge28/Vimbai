<!-- Qualified origin evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns linking a lot-origin claim to independent evidence.

# Does not own

This file does not own issuing certification or deciding entitlement.

# Invariants

Supplier assertion only is not verified; independent evidence must bind the same lot and claim

# Integration

~~~text
Lot-origin claim and owner evidence
   ↓
Qualified origin evidence
   ↓
Catalogue origin view
~~~

# Scalability

Page evidence references rather than documents

# Determinism

Freeze claim and proof edition

# Resource safety

Avoid exposing certificate contents

# Errors

Missing, Mismatched and ConflictingEvidence differ

# Serialization

Lot, claim source, qualification state and evidence refs

# Testing

**Proposed; NotRun.** Show a supplier-only statement as claimed, not independently verified.
