<!-- Classification scheme scope; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a scheme identity to authorized publisher, dataset and application scope.

# Does not own

This file does not own creating permissions or choosing official legal applicability.

# Invariants

Same code under multiple schemes remains separate. Scope lookup must not assume one default from matching text.

# Integration

~~~text
Approved scheme descriptors and requested context
   ↓
Classification scheme scope
   ↓
Classification reference readers
~~~

# Scalability

Index by exact issuer and scheme and page results.

# Determinism

Freeze dataset and publisher editions.

# Resource safety

Withhold private catalogue scope and membership.

# Errors

AmbiguousScheme, UnknownScheme and ScopeMismatch differ.

# Serialization

Store stable scheme ref, authority and application cut.

# Testing

**Proposed; NotRun.** Two schemes both use 100; without scope lookup remains ambiguous.
