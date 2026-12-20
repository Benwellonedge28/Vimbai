<!-- Catalogue operation identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope durable import operation identity.

# Does not own

This file does not own Import authorization or SKU identity.

# Invariants

Same operation and semantic content resolves once; changed vendor links conflict

# Integration

~~~text
Import adapter and scoped owner store
   ↓
Catalogue operation identity
   ↓
Import admission and recovery
~~~

# Scalability

Index by scope and operation, do not scan history

# Determinism

Canonical digest includes owner links not just count

# Resource safety

Recheck visibility on status read

# Errors

Changed digest versus unknown commit

# Serialization

Operation, scope, digest and durability status

# Testing

**Proposed; NotRun.** Lost reply gives original batch; swapped links refuse
