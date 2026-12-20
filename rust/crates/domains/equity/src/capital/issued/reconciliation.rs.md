<!-- Confirmed issued capital versus authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns matching authorized and issued units to the original register receipt.

# Does not own

This file does not own raising capital, settling proceeds or posting.

# Invariants

Only qualified issued units reduce unissued capacity. Missing cash evidence remains independently unresolved.

# Integration

~~~text
Issuer terms and scoped register records
   ↓
Confirmed issued capital versus authorization
   ↓
Equity reconciliation
~~~

# Scalability

Page by issuer and class.

# Determinism

Pin authorized edition and original receipt identity.

# Resource safety

Do not accept cross-issuer evidence.

# Errors

ReceiptUnverified and IssuedAmountConflict differ.

# Serialization

Store exact authorized, issued and unissued counts plus receipt ref.

# Testing

**Proposed; NotRun.** 100 authorized and 60 issued leaves 40; replay creates no additional shares.
