<!-- Emergency expenditure validates purpose and expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification against exact scoped temporary instrument.

# Does not own

This file does not own making emergency rules, funds movement or posting.

# Invariants

Check original institution, approved purpose, exact effective interval and named delegated role against verified evidence. Equal amount and role label do not establish eligibility. Keep expired authority available as historical evidence, never current admission.

# Integration

~~~text
Existing approved instrument and expenditure intent
   ↓
Emergency expenditure validates purpose and expiry
   ↓
Public procurement or budgets
~~~

# Scalability

Page temporary authorities by stable query and require unique applicable match.

# Determinism

Pin purpose and fiscal cut with explicit time source and policy revision.

# Resource safety

Use only authorized evidence; expired or ambiguous authority is not reused.

# Errors

InstrumentExpired, PurposeMismatch, InstrumentCoverageUnknown.

# Serialization

Instrument/edition and effective interval, scoped purpose, outcome and decision reference.

# Testing

**Proposed; NotRun.** Fixture approval is for transport until noon. A same-value food request or after-noon transport request fails while earlier qualifying use remains historical.
