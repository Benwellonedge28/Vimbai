<!-- Original Payroll owner readback; planned design only, no implementation claimed. -->

# Ownership

This file owns carry independent qualified payroll outcome proof.

# Does not own

This file does not own treating request as payment or posting.

# Invariants

Appointment or submission is not payment/posting; only exact Payroll owner receipt qualifies its own result.

# Integration

~~~text
Approved action, original scoped payroll result and current read grant
   ↓
Original Payroll owner readback
   ↓
HR payroll coordination
~~~

# Scalability

Resolve proof per exact original request.

# Determinism

Match worker, Book, period, revision and type.

# Resource safety

No other-Book or payroll result disclosure.

# Errors

ReceiptMismatch, OutcomeUnknown.

# Serialization

Record owner result independently of Ledger evidence.

# Testing

**Proposed; NotRun.** Wrong-subject receipt doesn't advance appointment payroll display.
