<!-- Catalogue contract: product configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify supported product setup references.

# Does not own

This file does not own Stock and order issuance.

# Invariants

Each configured option resolves to authorized exact edition

# Integration

~~~text
Definition and variant revision refs
   ↓
Catalogue contract: product configuration
   ↓
Catalogue resolver
~~~

# Scalability

Traverse options under configurable planner budgets

# Determinism

Stable sorted key order and cycle detection

# Resource safety

No recursion without bounded work

# Errors

Unknown option or cyclic reference rejected

# Serialization

Config version, component IDs and qualifiers

# Testing

**Proposed; NotRun.** Two-piece bundle IDs and replacement resolved without cycle
