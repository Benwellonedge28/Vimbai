<!-- Catalogue contract: product descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns Manage descriptive labels as versioned facts.

# Does not own

This file does not own Product identity resolution authority.

# Invariants

Translated or changed descriptors cannot mint a different product

# Integration

~~~text
Localized owner content and product ref
   ↓
Catalogue contract: product descriptor
   ↓
Listing readers
~~~

# Scalability

Page locale layer separately

# Determinism

Pin locale selection behavior

# Resource safety

Bound descriptor sizes by configurable resources

# Errors

Missing locale may fallback without rebind

# Serialization

Locale, product ref and descriptor version

# Testing

**Proposed; NotRun.** Rename no effect on original quote ref
