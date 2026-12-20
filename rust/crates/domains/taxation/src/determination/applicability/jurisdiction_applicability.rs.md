<!-- Exact taxpayer and jurisdiction context; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying scoped jurisdiction refs and effective rule edition for a calculation candidate.

# Does not own

This file does not own issuing legal interpretations or choosing default tax rates.

# Invariants

Same taxpayer labels across scopes cannot qualify a rate from another scope or period.

# Integration

~~~text
Taxpayer and independently reviewed jurisdiction inputs
   ↓
Exact taxpayer and jurisdiction context
   ↓
Rule-selection precondition
~~~

# Scalability

Lookup only exact taxpayer scope and period.

# Determinism

Pin effective and recorded cutoffs.

# Resource safety

Do not expose other-scope taxpayer details.

# Errors

UnknownJurisdiction and ScopeMismatch differ.

# Serialization

Store stable scope, jurisdiction and applicable edition refs.

# Testing

**Proposed; NotRun.** Two same-named taxpayers without evidence yield unresolved context rather than default rate.
