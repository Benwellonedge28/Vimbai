<!-- Scoped classification alias lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving alias overlays within scheme, edition and tenant.

# Does not own

This file does not own publishing canonical taxonomy or financial mapping.

# Invariants

A tenant’s rename cannot alter other tenants or historical editions.

# Integration

~~~text
Alias overlay and original code
   ↓
Scoped classification alias lookup
   ↓
Code lookup/history
~~~

# Scalability

Index by scheme and edition; page candidates.

# Determinism

Pin overlay precedence and source edition.

# Resource safety

Authorize overlay before reading aliases.

# Errors

UnknownAlias and CompetingAliases differ.

# Serialization

Store original code, display alias, scoped concept and edition.

# Testing

**Proposed; NotRun.** Tenant A rename preserves prior edition; tenant B retains canonical name.
