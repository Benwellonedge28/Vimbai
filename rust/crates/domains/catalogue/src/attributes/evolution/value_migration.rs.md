<!-- Catalogue contract: value migration; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage value transformation results.

# Does not own

This file does not own Mutating active historical values.

# Invariants

Preserve original and converted representation simultaneously until approved

# Integration

~~~text
Qualified schema change and original value ref
   ↓
Catalogue contract: value migration
   ↓
Cutover review
~~~

# Scalability

Process bounded resumption pages

# Determinism

Original input and transform version pin result

# Resource safety

Don't truncate on resource budget exhaustion

# Errors

Unknown conversion blocks affected batch

# Serialization

Original value ref, result and transform revision

# Testing

**Proposed; NotRun.** Failed conversion leaves original unchanged
