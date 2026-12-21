<!-- Catalogue contract: reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify scoped attribute references.

# Does not own

This file does not own Foreign object publication.

# Invariants

Referenced definitions must be accessible and acyclic where used in composition

# Integration

~~~text
Registry scoped identity and reference value
   ↓
Catalogue contract: reference
   ↓
Attribute validator
~~~

# Scalability

Use bounded traversal with visited set

# Determinism

Same snapshot resolves same IDs

# Resource safety

Stop before reading unauthorized descriptions

# Errors

Wrong scope and cycle reject

# Serialization

Reference kind, owner ID and edition

# Testing

**Proposed; NotRun.** A to B to A fails before configuring bundle
