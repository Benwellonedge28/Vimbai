# registry/indexes/namespace.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The register has fewer than 200 currencies, and nothing looks one up this way often enough to need an index.

<!-- Namespace-qualified currency lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns indexing stable currency identity by authority namespace.

# Does not own

This file does not own foreign-exchange conversion or legal tender decisions.

# Invariants

Same display label cannot join fiat and local-token identities; an explicitly qualified namespace is required for a unique selection.

# Integration

~~~text
Scoped currency registrations
   ↓
Namespace-qualified currency lookup
   ↓
Registry resolver
~~~

# Scalability

Page by namespace and original code.

# Determinism

Pin registry edition before ordering candidates.

# Resource safety

Never expose private token namespaces without authority.

# Errors

UnknownNamespace, AmbiguousCode and NoMatch remain distinct.

# Serialization

Store typed namespace, native code and source edition.

# Testing

**Proposed; NotRun.** Same display label on local token and fiat remains two identities with no implicit conversion.
