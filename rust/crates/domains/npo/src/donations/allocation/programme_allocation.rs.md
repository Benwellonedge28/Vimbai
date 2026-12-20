<!-- Restricted gift programme allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a qualified donation slice to an eligible programme.

# Does not own

This file does not own changing donor restrictions or committing a payment.

# Invariants

Restricted USD100 cannot be used by a different programme, and allocations reserve only available eligible balances under current state.

# Integration

~~~text
Qualified restricted gift and programme reference
   ↓
Restricted gift programme allocation
   ↓
Fund reservation reviewer
~~~

# Scalability

Stream allocations with bounded scope-indexed reads.

# Determinism

Pin exact restriction edition, amount and programme IDs.

# Resource safety

Approval cannot overbook a concurrent committed balance.

# Errors

IneligibleProgramme, InsufficientEligible and UnqualifiedGift differ.

# Serialization

Store exact currency/amount and restriction/commitment refs.

# Testing

**Proposed; NotRun.** USD100 restricted to A and USD70 already committed leaves USD30 eligible; B cannot claim any.
