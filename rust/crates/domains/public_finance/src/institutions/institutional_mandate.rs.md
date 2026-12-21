<!-- Effective institutional mandate binding; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying a mandate reference to the explicit institution, purpose and fiscal interval.

# Does not own

This file does not own issuing permissions, policy judgment or payment.

# Invariants

A role label is not authority across institution or time. Historical decisions retain original scoped mandate references.

# Integration

~~~text
Institution and independently issued mandate record
   ↓
Effective institutional mandate binding
   ↓
Fiscal authority check
~~~

# Scalability

Index by institution and valid period.

# Determinism

Pin effective time and recorded mandate edition.

# Resource safety

Restrict records to authorized institution.

# Errors

WrongInstitution and ExpiredMandate cover different failures.

# Serialization

Store institution, purpose, intervals and original mandate reference.

# Testing

**Proposed; NotRun.** Officer approved in institution A/F1 cannot qualify B or later period by name alone.
