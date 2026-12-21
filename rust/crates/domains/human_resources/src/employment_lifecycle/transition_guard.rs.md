<!-- Prevent notice-to-final-pay leap; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify allowable employment transitions from evidenced current state.

# Does not own

This file does not own automatically running offboarding actions.

# Invariants

Notice acknowledged only, no revocation or final pay; actual exit evidence still needs distinct effects.

# Integration

~~~text
Notice, actual exit proof and current scoped authority
   ↓
Prevent notice-to-final-pay leap
   ↓
Employment admission guard
~~~

# Scalability

Bound transitions per stable employment lineage.

# Determinism

Pin expected revision and date cut.

# Resource safety

Refuse current changes from future state.

# Errors

TransitionPrerequisiteMissing.

# Serialization

Store prior/current evidence and allowed transition type.

# Testing

**Proposed; NotRun.** Try early closure after formal notice; no effect.
