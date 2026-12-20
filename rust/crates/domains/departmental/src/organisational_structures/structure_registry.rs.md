<!-- Scoped structure edition registry; planned design only, no implementation claimed. -->

# Ownership

This file owns store coherent hierarchy identity/edition references.

# Does not own

This file does not own executing administrative changes.

# Invariants

After approved reparent previous reporting cut remains available; functional edges cannot rewrite it.

# Integration

~~~text
Approved hierarchies and effective history
   ↓
Scoped structure edition registry
   ↓
Reporting structure lookup
~~~

# Scalability

Index exact scopes and active edition.

# Determinism

Pin effective boundaries and stable edge identities.

# Resource safety

No claiming mixed revision as active.

# Errors

GraphEditionUnknown.

# Serialization

Keep original and successor graph IDs.

# Testing

**Proposed; NotRun.** Query old and new scopes without blending relationships.
