<!-- Catalogue contract: definition namespace; planned design only, no implementation claimed. -->

# Ownership

This file owns Isolate definition identity namespaces.

# Does not own

This file does not own Tenant assignment.

# Invariants

Same alias in another namespace cannot rebind a historical ID

# Integration

~~~text
Registry and authorized scope
   ↓
Catalogue contract: definition namespace
   ↓
Definition resolution
~~~

# Scalability

Namespace-first indexed lookup

# Determinism

Retain stable IDs through rename

# Resource safety

Do not enumerate unauthorized namespaces

# Errors

Unknown and retired remain distinguishable

# Serialization

Scope, namespace and definition ID

# Testing

**Proposed; NotRun.** Rename leaves historic quote linked
