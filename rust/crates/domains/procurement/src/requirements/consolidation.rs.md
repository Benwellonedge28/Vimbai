<!-- Consolidate demand; planned design only, no implementation claimed. -->

# Ownership

This file owns Aggregate compatible approved requirement lines with contribution lineage.

# Does not own

This file does not own Award or order authorization.

# Invariants

Consolidating approved demand does not confer spending authority

# Integration

~~~text
Requirement records
   ↓
Consolidate demand
   ↓
Procurement planning
~~~

# Scalability

Stream lines grouped by qualified unit

# Determinism

Canonical group order and stable members

# Resource safety

Reject cross-Book reuse before loading private terms

# Errors

Duplicate contribution conflicts

# Serialization

Group revision and contribution IDs

# Testing

**Proposed; NotRun.** Twelve aggregated items remain demand only
