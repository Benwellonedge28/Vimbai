<!-- Authorized structural descendants; planned design only, no implementation claimed. -->

# Ownership

This file owns read qualified acyclic subtree under exact hierarchy version.

# Does not own

This file does not own modifying membership or handing out grants.

# Invariants

After approved reparent old snapshot has earlier subtree; valid functional relations don't become descendants.

# Integration

~~~text
Scoped selected node and hierarchy proof
   ↓
Authorized structural descendants
   ↓
Department report
~~~

# Scalability

Page permitted descendants under fixed watermark.

# Determinism

Pin identity and relation-kind roles.

# Resource safety

No nonstructural traversal by default.

# Errors

ScopeGap, EdgeKindMismatch.

# Serialization

Persist authorized result refs and snapshot ID.

# Testing

**Proposed; NotRun.** Functional link creates no added operational descendant.
