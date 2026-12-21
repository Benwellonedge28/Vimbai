<!-- Billable milestone binds accepted quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns billing proposal allocation to verified acceptance.

# Does not own

This file does not own fulfilment, contract assent or charging funds.

# Invariants

Only qualified accepted quantities can become candidates under fixed unit and applied rate. Observations and unresolved remainder stay separately visible. Original duplicate tick reuses its candidate without issuing or charging.

# Integration

~~~text
Scoped milestone receipt and qualified rate
   ↓
Billable milestone binds accepted quantity
   ↓
Draft billing workflow
~~~

# Scalability

Page original acceptance evidence without silent truncation.

# Determinism

Pin line/cut, revision and unit.

# Resource safety

Never mutate original evidence.

# Errors

UnacceptedQuantity, UnitMismatch, ReplayConflict.

# Serialization

Milestone and acceptance IDs, exact units and draft Money.

# Testing

**Proposed; NotRun.** 10 observed, 7 accepted ×USD2 gives USD14 draft; duplicate creates no second invoice.
