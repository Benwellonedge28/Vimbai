<!-- Instrument issuance versus funded status; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying issuer evidence for an exact instrument version.

# Does not own

This file does not own issuing instruments or asserting payment.

# Invariants

Issuance evidence may qualify issued status only and must not imply drawdown or settlement.

# Integration

~~~text
Versioned arrangement and issuer reference
   ↓
Instrument issuance versus funded status
   ↓
Instrument status
~~~

# Scalability

Page scoped issuance evidence.

# Determinism

Preserve issuer reference and terms edition.

# Resource safety

No provider dispatch from a confirmation check.

# Errors

UnknownIssuance and IssuedUnfunded are distinct.

# Serialization

Store issuance, drawdown and settlement refs independently.

# Testing

**Proposed; NotRun.** An issuance receipt and legacy paid label do not replace a matched bank receipt.
