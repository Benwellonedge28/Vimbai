<!-- Released allotment is smaller than enacted authority; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified fiscal release decisions and accrued eligibility.

# Does not own

This file does not own enacting budget, authorizing payments or determining legal authority independently.

# Invariants

Enacted authority and release are distinct quantities. A scoped commitment can use only qualified released headroom of the controlling fiscal edition. Approved later increase cannot backdate past eligibility. Subject to scope, a verified approved withdrawal is separate from earlier amount and cannot erase cleared history.

# Integration

~~~text
Approved authority and qualified release decision
   ↓
Released allotment is smaller than enacted authority
   ↓
Public expenditure gate
~~~

# Scalability

Maintain exact per-period release/outstanding coverage with bounded pages.

# Determinism

Bind fiscal period, purpose and controlling revision with original decision IDs.

# Resource safety

Require current delegated authority; no transfer of funds.

# Errors

ReleaseInsufficient, FiscalScopeMismatch, AuthorityRevisionChanged.

# Serialization

Institution/fiscal/authority IDs, approved and released Money and revision refs.

# Testing

**Proposed; NotRun.** USD100 enacted, USD60 released; USD70 fails. Later valid USD20 increment affects only new approved edition.
