<!-- Historical chart reference validity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact named chart mapping under accounting owner authority.

# Does not own

This file does not own renaming ledger accounts or replaying past postings.

# Invariants

Different accepted mappings before/after date keep original posted dimension unchanged.

# Integration

~~~text
Approved chart mapping and original accounting fact
   ↓
Historical chart reference validity
   ↓
Dimension lookup
~~~

# Scalability

Read scoped mapping intervals under authorized chart.

# Determinism

Use exact effective dates and source type.

# Resource safety

Do not default current chart on absent history.

# Errors

ChartMappingMissing.

# Serialization

Keep old/new proof IDs and effective scopes.

# Testing

**Proposed; NotRun.** Change mapping and check prior journal label untouched.
