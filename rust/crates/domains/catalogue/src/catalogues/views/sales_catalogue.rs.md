<!-- Catalogue contract: sales catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns Project sale-descriptive listing terms.

# Does not own

This file does not own Stock or quote acceptance.

# Invariants

Sellable quantity only presented with independently qualified proof

# Integration

~~~text
Sales catalogue edition and Inventory snapshot
   ↓
Catalogue contract: sales catalogue
   ↓
Sales quote discovery
~~~

# Scalability

Scoped multi-read by page

# Determinism

Pin edition and freshness cut

# Resource safety

Qualify each stock field before response

# Errors

Stale availability labeled unknown

# Serialization

Listing terms and separate stock evidence

# Testing

**Proposed; NotRun.** Cached ten must not appear guaranteed
