<!-- Book-scoped bank account mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns binding stable provider IDs to Book-local account identities.

# Does not own

This file does not own custody or payment routing.

# Invariants

Use qualified provider and Book identity rather than masked names; renaming adds an alias.

# Integration

~~~text
Scoped provider account ID
   ↓
Book-scoped bank account mapping
   ↓
Bank feed and history
~~~

# Scalability

Page within one Book.

# Determinism

Pin stable IDs and alias edition.

# Resource safety

Do not expose other Books’ identifiers.

# Errors

Unknown and ambiguous differ from denied.

# Serialization

Store Book/provider IDs and alias history.

# Testing

**Proposed; NotRun.** Same mask in two Books resolves separately; rename preserves linkage.
