<!-- Search by scoped qualified alias; planned design only, no implementation claimed. -->

# Ownership

This file owns project authorized current/historical lookup results.

# Does not own

This file does not own granting rights or merging same-name units.

# Invariants

Same code another entity not disclosed; old alias resolves within historical interval only.

# Integration

~~~text
Authorized scope and qualified alias cut
   ↓
Search by scoped qualified alias
   ↓
Department search
~~~

# Scalability

Filter before paging or counting rows.

# Determinism

Stable alias order and canonical identity.

# Resource safety

Never infer another entity matches from error or totals.

# Errors

ScopeDenied, AliasUnknown.

# Serialization

Return original identity and authorized label only.

# Testing

**Proposed; NotRun.** Duplicate code in other entity hidden and no grants.
