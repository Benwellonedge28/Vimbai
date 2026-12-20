<!-- Catalogue contract: replacement; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind approved replacement relationship.

# Does not own

This file does not own Automatic quote migration.

# Invariants

Replacement preserves distinct IDs and cannot introduce graph cycles

# Integration

~~~text
Original, successor and scoped approval
   ↓
Catalogue contract: replacement
   ↓
Catalogue near alternatives
~~~

# Scalability

Index lineage and enforce traversal budget

# Determinism

Deterministic path and cycle checks

# Resource safety

No change to already accepted substitutes

# Errors

Cycle and wrong scope separated

# Serialization

Original and successor IDs with effective revision

# Testing

**Proposed; NotRun.** A to B and B to A blocks activation
