<!-- Split observed cash from forecast delta; planned design only, no implementation claimed. -->

# Ownership

This file owns Projected position.

# Does not own

This file does not own Moving or releasing cash.

# Invariants

Publish observed baseline and separately dated expected increase.

# Integration

~~~text
Cash snapshot and scenario
   ↓
Split observed cash from forecast delta
   ↓
Dashboard
~~~

# Scalability

Page currencies.

# Determinism

Pin time horizon and currency.

# Resource safety

No overwrite of real position.

# Errors

ActualBasisUnknown.

# Serialization

Actual and expected components.

# Testing

**Proposed; NotRun.** USD20 expected does not change current available cash.
