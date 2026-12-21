<!-- Disputed amounts stay contextual; planned design only, no implementation claimed. -->

# Ownership

This file owns exact disputed portion and its scoped item reference.

# Does not own

This file does not own resolving disputes or writing off balances.

# Invariants

A claim or promise does not reduce amount due; missing dispute amount is not zero.

# Integration

~~~text
Dispute evidence
   ↓
Disputed amounts stay contextual
   ↓
Authorized collection review
~~~

# Scalability

Page related cases.

# Determinism

Bind exact amount and item edition.

# Resource safety

Do not trigger outbound contact.

# Errors

MissingAmount and CurrencyMismatch differ.

# Serialization

Persist scope and amounts separately from open balance.

# Testing

**Proposed; NotRun.** USD100 due remains due with USD50 promise and USD20 dispute.
