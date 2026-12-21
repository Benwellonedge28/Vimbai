<!-- Constrain variance tolerance; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate discrepancy proposal after qualified identity and acceptance.

# Does not own

This file does not own Receipt or payable recognition.

# Invariants

Tolerance cannot upgrade held unit to accepted

# Integration

~~~text
Versioned matching policy and acceptance fact
   ↓
Constrain variance tolerance
   ↓
Bill review
~~~

# Scalability

Batch exact calculations by currency

# Determinism

Pin version, dimensions and exact delta

# Resource safety

Cap write intent via policy not numeric resemblance

# Errors

Incompatible units block arithmetic

# Serialization

Qualified exact amount and discrepancy reason

# Testing

**Proposed; NotRun.** USD25 minus22.50 flags2.50
