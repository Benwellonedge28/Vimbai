<!-- Unsettled obligations before residual distributions; planned design only, no implementation claimed. -->

# Ownership

This file owns determining which original obligations still need qualified settlement evidence.

# Does not own

This file does not own authorizing waivers, sending funds or recognizing accounting effects.

# Invariants

Only scoped confirmed payment or independently approved waiver reduces verified outstanding. Missing proof does not free residual capital.

# Integration

~~~text
Debt obligation and independently qualified settlement references
   ↓
Unsettled obligations before residual distributions
   ↓
Dissolution reviewer
~~~

# Scalability

Stream obligation and evidence lists independently.

# Determinism

Pin exact currencies, cutoff and original obligations.

# Resource safety

Keep external payments and confidential creditors isolated from calculation.

# Errors

ProofMissing, WaiverPending and ReceiptScopeMismatch differ.

# Serialization

Store owed, paid, waived and open amounts separately.

# Testing

**Proposed; NotRun.** USD3,000 owed with no proof blocks unrestricted residual; USD2,500 confirmed leaves USD500 without waiver.
