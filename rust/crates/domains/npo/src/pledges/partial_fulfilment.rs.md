<!-- Partial pledge fulfillment reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns applying proven receipt references once to outstanding pledge amounts.

# Does not own

This file does not own generating receipt from a schedule or recognizing income.

# Invariants

Same original receipt cannot fulfill a pledged amount twice. Apply only the amount independently qualified and linked to scope.

# Integration

~~~text
Scoped receipt and original pledge
   ↓
Partial pledge fulfillment reconciliation
   ↓
Pledge fulfillment tracker
~~~

# Scalability

Index by pledge and receipt; no fixed receipt count.

# Determinism

Pin exact covered amount and operation.

# Resource safety

No follow-up transfer or message from reconciliation.

# Errors

WrongPledge, DuplicateConflict and InvalidAmount differ.

# Serialization

Store receipt application and remaining amount separately.

# Testing

**Proposed; NotRun.** Qualify USD30 against USD100 once; two repeats leave USD70.
