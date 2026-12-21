<!-- Explicit zero line continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns deliberate zero-valued line payload.

# Does not own

This file does not own revision authority or spend allowance.

# Invariants

An explicit zero amount remains different from absent line and remains independently addressable after revision.

# Integration

~~~text
Budget revision input
   ↓
Explicit zero line continuity
   ↓
Edition reader
~~~

# Scalability

Stream sparse lines without suppressing deliberately stored zero lines.

# Determinism

Maintain stable line identity and exact currency zero.

# Resource safety

Do not convert missing input into a zero line.

# Errors

MissingMoney, InvalidCurrency.

# Serialization

Encode explicit exact zero with currency and dimensions.

# Testing

**Proposed; NotRun.** Keep both departmental lines and exact USD0 after approved revision.
