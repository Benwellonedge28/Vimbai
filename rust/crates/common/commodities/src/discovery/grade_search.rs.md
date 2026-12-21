<!-- Market nickname grade search; planned design only, no implementation claimed. -->

# Ownership

This file owns looking up scoped grade candidates by nickname.

# Does not own

This file does not own equivalence approval or stock mutation.

# Invariants

Names are not identity; distinct grades sharing a nickname stay separate

# Integration

~~~text
Grade query and registry
   ↓
Market nickname grade search
   ↓
Catalogue reference selector
~~~

# Scalability

Index names and page scoped matches

# Determinism

Use pinned normalization and stable grade ordering

# Resource safety

Check scope before returning candidate names

# Errors

Ambiguous is not NotFound

# Serialization

Nickname, grade identifiers and source editions

# Testing

**Proposed; NotRun.** Two grades sharing a nickname yield separate candidates requiring explicit selection.
