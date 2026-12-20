<!-- Bind costing context; planned design only, no implementation claimed. -->

# Ownership

This file owns Build qualified trade and allocation context references.

# Does not own

This file does not own Costing calculations or Inventory valuation.

# Invariants

No cross-Book scope or mixed settlement figures

# Integration

~~~text
Trade line and owned cost refs
   ↓
Bind costing context
   ↓
Costing request
~~~

# Scalability

Page stable line data under one cut

# Determinism

Pin context and source revisions

# Resource safety

Validate scope before dereference

# Errors

Ambiguous ownership blocks request

# Serialization

Book, currency and scope versions

# Testing

**Proposed; NotRun.** Identical reference in another Book cannot merge
