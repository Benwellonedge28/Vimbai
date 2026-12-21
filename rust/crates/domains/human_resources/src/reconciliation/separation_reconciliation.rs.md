<!-- Exit effects owned separately; planned design only, no implementation claimed. -->

# Ownership

This file owns compare notice, actual exit, access owner and pay receipt status.

# Does not own

This file does not own posting/processing settlement or revocation.

# Invariants

Future acknowledgement creates no final pay/access effect; actual exit alone doesn't prove either.

# Integration

~~~text
Scoped original notice, exit and independent owner proof slots
   ↓
Exit effects owned separately
   ↓
Offboarding assurance
~~~

# Scalability

Check receipts per actual owner and date.

# Determinism

Pin exact worker/Book/time match.

# Resource safety

Do not fill missing owner state via acknowledgment.

# Errors

AccessUnverified, SettlementUnverified.

# Serialization

Store stage statuses with separate opaque refs.

# Testing

**Proposed; NotRun.** Exit confirmation without access/settlement leaves gaps.
