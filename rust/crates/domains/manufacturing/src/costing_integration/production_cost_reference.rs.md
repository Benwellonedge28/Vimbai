<!-- Production cost line, aggregate and posting are separate; planned design only, no implementation claimed. -->

# Ownership

This file owns manufacturing evidence view of independent owner results.

# Does not own

This file does not own calculating Costing totals or financial posting.

# Invariants

Bind Costing receipt to exact work/lot/original operation. Qualified cost line remains visible when aggregate refresh is stale. Posting waits for matching owner receipt. Duplicate link cannot execute another owner effect.

# Integration

~~~text
Scoped Costing lines and verified aggregate/posting evidence
   ↓
Production cost line, aggregate and posting are separate
   ↓
Production cost review
~~~

# Scalability

Page stable cost categories and gaps.

# Determinism

Pin original operation, currency and source cut.

# Resource safety

No posting or financial dispatch.

# Errors

CostScopeMismatch, AggregateUnverified, PostingUnknown.

# Serialization

Work and lot IDs plus separate line, aggregate and posting refs.

# Testing

**Proposed; NotRun.** Qualified line with stale total is line only; refreshing total still does not imply posting.
