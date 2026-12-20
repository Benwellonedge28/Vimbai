<!-- Book context; planned design only, no implementation claimed. -->

# Ownership

This file owns Book-qualified sales context.

# Does not own

This file does not own Book enrollment or customer identity.

# Invariants

Require commercial lookup under exact Book ID and active grant

# Integration

~~~text
Books scope evidence
   ↓
Book context
   ↓
Sales command admission
~~~

# Scalability

Batch only within one scoped cut

# Determinism

Resolve stable IDs instead of labels

# Resource safety

Do not retain another Book's display data

# Errors

Wrong scope returns denied or concealed not-found

# Serialization

Book ID and grant revision

# Testing

**Proposed; NotRun.** Adjacent Books with same customer label never cross-resolve
