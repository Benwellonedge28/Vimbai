<!-- Fiscal evidence provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns typed lineage links across approval and posting trails.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Attachment verifies bytes only, not completion, coverage or journal ownership.

# Integration

~~~text
Evidence source and posting authority
   ↓
Fiscal evidence provenance
   ↓
Oversight trace
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

attachment_ref, authority_ref and independent durable posting state

# Testing

**Proposed; NotRun.** Valid cited attachment plus approved authority and missing posting results in trace incomplete.
