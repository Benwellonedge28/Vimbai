<!-- Guarantee scenario bounds are not actual liability; planned design only, no implementation claimed. -->

# Ownership

This file owns historical qualified contingent exposure and projected range reference.

# Does not own

This file does not own trigger legal determination, recognizing payable or executing settlement.

# Invariants

Keep issued exposure, modeled low/high values and qualified trigger evidence distinct. Exact trigger and Accounting recognition are independent prerequisites for a payable view; midpoint estimates do not become actuals. Preserve original approved stress input and the resulting range.

# Integration

~~~text
Scoped guarantee evidence and approved stress scenario
   ↓
Guarantee scenario bounds are not actual liability
   ↓
Fiscal report and Accounting review
~~~

# Scalability

Page exposures by institution, guarantee edition and currency.

# Determinism

Freeze scenario vintage and separate trigger cut, never sum across currencies without qualified basis.

# Resource safety

Keep results advisory until governing owner decisions are received.

# Errors

ExposureUnqualified, TriggerUnverified, CurrencyBasisMismatch.

# Serialization

Guarantee and scenario IDs, originally approved range, currency and explicit trigger/recognition state.

# Testing

**Proposed; NotRun.** USD5–15 modeled range without trigger remains projection, not USD10 liability.
