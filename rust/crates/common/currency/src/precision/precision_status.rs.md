# precision/precision_status.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Not known and not applicable are values of `MinorUnits` in `precision/minor_units.rs`.

<!-- Known display precision does not authorize numeric amount admission; planned design only, no implementation claimed. -->

# Ownership

This file owns provenance and applicability of precision metadata by operation.

# Does not own

This file does not own rounding or qualifying a payment.

# Invariants

Separate verified registry precision from compatibility default or unknown status. Display precision does not authorize rounding of exact Money. A valid explicit zero needs valid currency scope but not a fabricated FX rate. Unsupported precision metadata blocks qualified provider admission, not valid raw archival text.

# Integration

~~~text
Currency edition and request purpose
   ↓
Known display precision does not authorize numeric amount admission
   ↓
Money codecs and policy admission
~~~

# Scalability

Resolve metadata from bounded versioned entries.

# Determinism

Pin purpose, scale edition and original exact amount reference.

# Resource safety

No silent float conversion or invented default authority.

# Errors

PrecisionMetadataUnknown, UnsupportedScale, DisplayOnly.

# Serialization

Currency ID, precision kind/edition and typed qualification.

# Testing

**Proposed; NotRun.** Unknown code may legacy display at two decimals; qualified posting rejects it and known zero retains exact representation.
