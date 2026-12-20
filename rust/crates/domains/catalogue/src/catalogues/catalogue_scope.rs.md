<!-- Catalogue scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve scope carried with catalogues and entries.

# Does not own

This file does not own Access grants or tenant activation.

# Invariants

No fallback across catalogues or Books on failed identifier lookup

# Integration

~~~text
Tenancy and Book scope
   ↓
Catalogue scope
   ↓
Catalogue query admission
~~~

# Scalability

Scope index before fetching descriptions

# Determinism

Stable keys dominate mutable aliases

# Resource safety

Filter before pagination counts or export

# Errors

Denied or concealed missing per owner policy

# Serialization

Typed Book, catalogue and offering ID

# Testing

**Proposed; NotRun.** Two same-name offerings resolve only with scoped key
