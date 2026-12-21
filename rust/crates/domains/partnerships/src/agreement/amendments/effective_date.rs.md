<!-- Separate proposed and actual effective date; planned design only, no implementation claimed. -->

# Ownership

This file owns Date-qualified current terms or pending.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

July 1 valuation alone is no switch date.

# Integration

~~~text
Pinned calendar and approved version
   ↓
Separate proposed and actual effective date
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending.
