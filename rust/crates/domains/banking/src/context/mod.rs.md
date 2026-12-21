# Ownership

This file owns request-context resolution before scoped account lookup.

# Does not own

This file does not own account ownership determinations or connector credentials.

# Invariants

The lookup key is Book, provider and original source account ID. A masked label never qualifies a global fallback.

# Integration

~~~text
request envelope
   ↓
banking context resolver
   ↓
scoped account lookup
~~~

# Scalability

Batch by qualified Book and provider, with no validity cap on accounts.

# Determinism

Identical scoped tuples resolve independently of display aliases and processing order.

# Resource safety

Reject absent or mismatched context before invoking downstream reads.

# Errors

ScopeMissing and ScopeMismatch produce no account data.

# Serialization

Version book_id, provider_id and source_account_id as separately typed fields.

# Testing

Proposed; NotRun. Use the same masked label in Books A and B. An identifier only known to B must not resolve under A; rename A without changing the lookup identity.

Provenance: pinned owner source, line 439; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#A`.
