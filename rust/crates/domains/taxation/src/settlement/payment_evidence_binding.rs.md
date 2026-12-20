<!-- Verified tax payment versus obligation application; planned design only, no implementation claimed. -->

# Ownership

This file owns binding independently observed payment to exact scope and optional matched application.

# Does not own

This file does not own transferring money or automatically allocating a receipt.

# Invariants

Verified payment is unapplied until the owning obligation records the matched application. Exact replay changes no amount.

# Integration

~~~text
Qualified receipt and independent application record
   ↓
Verified tax payment versus obligation application
   ↓
Obligation outstanding view
~~~

# Scalability

Index by receipt and scoped obligation.

# Determinism

Bind period, exact amount and original application identity.

# Resource safety

Do not create application from receipt-only proof.

# Errors

Unapplied, WrongObligation and DuplicateConflict differ.

# Serialization

Record observed receipt, applied amount and remaining exact balance separately.

# Testing

**Proposed; NotRun.** USD6 received against USD10 keeps USD10 open until application; afterward USD4 remains.
