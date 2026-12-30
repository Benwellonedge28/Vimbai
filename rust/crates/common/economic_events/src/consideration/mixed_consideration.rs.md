## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Mixed consideration preserves incomparable measures; planned design only, no implementation claimed. -->

# Ownership

This file owns typed distinct consideration legs and optional valuation evidence links.

# Does not own

This file does not own valuing a nonmonetary leg or recognizing a financial entry.

# Invariants

Keep explicit monetary and nonmonetary legs with original identities and units. Never sum incompatible legs into scalar consideration unless qualified owner valuation and common basis is named; even then retain each original. Missing amount remains unresolved, not exact zero.

# Integration

~~~text
Qualified owner measurement and consideration terms
   ↓
Mixed consideration preserves incomparable measures
   ↓
Accounting or valuation intake
~~~

# Scalability

Page exact leg references at one scope and cut.

# Determinism

Pin measure semantics and optional valuation vintage without reinterpreting earlier observations.

# Resource safety

Use exact Money and quantity types; no automatic transaction effect.

# Errors

MeasureUnknown, IncompatibleBasis, ValuationUnverified.

# Serialization

Consideration and leg IDs, exact values/currency/units and optional separate valuation.

# Testing

**Proposed; NotRun.** USD12 plus two service units stays two legs; absent service valuation yields no scalar total.
