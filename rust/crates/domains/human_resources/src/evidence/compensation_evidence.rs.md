<!-- Original compensation and correction receipt types; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact original rate and independent correction source.

# Does not own

This file does not own posting or treating requested adjustment as payment.

# Invariants

24 × USD10 original USD240 and +2 × same qualified rate candidate20 remain separate.

# Integration

~~~text
Original qualified remuneration proof and later time approval
   ↓
Original compensation and correction receipt types
   ↓
Payroll/HR reconciler
~~~

# Scalability

Page exact source proofs by scope.

# Determinism

Freeze currencies, rates and dates.

# Resource safety

Do not accept receipt labels as posted proof.

# Errors

RateEvidenceUnknown.

# Serialization

Record original amount and separately qualified request details.

# Testing

**Proposed; NotRun.** Both amounts retain source role, original unchanged.
