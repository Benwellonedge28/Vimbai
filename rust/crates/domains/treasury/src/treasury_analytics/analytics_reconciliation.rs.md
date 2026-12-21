<!-- Reconcile typed source periods before aggregation; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified provenance comparison.

# Does not own

This file does not own Approval of funding, external funds execution, posting or credentials.

# Invariants

Same total with wrong fiscal or currency associations fails.

# Integration

~~~text
Versioned scoped position inputs and original currency mappings
   ↓
Reconcile typed source periods before aggregation
   ↓
Authorized administrative and advisory evidence consumers
~~~

# Scalability

Page bounded original sources under one fixed effective cut.

# Determinism

Pin original scope, Money denomination, authorized rules and exact evidence editions.

# Resource safety

Do not mutate financial or application authority from partial evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry original scoped links with exact values and separately qualified stages.

# Testing

**Proposed; NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile.
