<!-- Scoped reference alias identity; planned design only, no implementation claimed. -->

# Ownership

This file owns approved source namespace binding to stable reference ID.

# Does not own

This file does not own interpreting legal jurisdiction or merging by display label.

# Invariants

Preserve both scoped reference IDs for equally named concepts. Unscoped ambiguous lookup returns explicit candidates only within authorized scope, never a merge.

# Integration

~~~text
Qualified source revisions
   ↓
Scoped reference alias identity
   ↓
Reference lookup and migration
~~~

# Scalability

Index by scoped namespace and edition and page candidate IDs.

# Determinism

Pin normalization and registry cut.

# Resource safety

Avoid disclosing unauthorized candidates.

# Errors

UnresolvedAlias, AmbiguousAlias, ConflictingBinding.

# Serialization

Issuer/namespace and original code, target ID, effective interval.

# Testing

**Proposed; NotRun.** Same-name jurisdiction references remain distinct and require exact source scope.
