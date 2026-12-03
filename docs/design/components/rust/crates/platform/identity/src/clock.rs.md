# Identity clock — implementation specification
Status: D2 candidate; target D4. Source blob 96a0ec3a76ca9d22c64351a46bd2f4caff5744a5.
Authority: identity claims design; owns pure UTC conversion, not clock acquisition, fiscal calendars or expiry policy.

## Interface and representation
Retain `MICROSECONDS_PER_HOUR: i64`, `parse_iso(&str)->Option<i64>` and `to_iso(i64)->String` as compatibility adapters. Add `parse_checked(&str)->Result<i64,TimeError>` and `format_checked(i64)->Result<String,TimeError>`. Proposed `TimeError` variants: Syntax, Calendar, Precision, Overflow, UnsupportedOffset. No clock reads or globals. UTC Unix microseconds are signed; duration arithmetic uses checked addition/subtraction. Consumers must not interpret parse failure as epoch or unlimited validity.

## Algorithm
Accept ASCII YYYY-MM-DDTHH:MM:SS with optional 1–6 fractional digits and exactly one Z or +00:00 suffix. Legacy suffixless inputs are accepted only through an explicitly versioned migration parser, never credential validation. Reject date-only, leap seconds, non-UTC offsets, extra fields and invalid month/day/hour/minute/second. Validate Gregorian leap years (divisible by 4 except centuries unless divisible by 400). Convert civil date using existing era algorithm with i128 intermediates and checked conversion to i64. Right-pad fractional digits by multiplication, never slice unvalidated UTF-8. Canonical output uses UTC +00:00 and six fractional digits if nonzero. Extended signed years must be supported by a separately documented version or rejected by checked formatting; retain existing to_iso only for legacy display. No silent precision truncation. No arbitrary operational date cutoff; representational bounds and wire grammar are explicit.

## Integration and failure
Identity runtime supplies trusted wall-clock evidence; elapsed session time requires monotonic runtime evidence. Clock rollback or unavailable trustworthy time blocks new security grants, not unrelated Books. Offline expiry cannot be extended by changing local wall clock. Pure conversion is stateless and needs no network, keys, storage or recovery. No personal data in errors. Resource use is linear in bounded input inspection; reject excessive input using grammar length, not an arbitrary business ceiling. No unsafe code.

## Acceptance
C1 epoch parses to 0; C2 1969-12-31T23:59:59.999999Z parses to -1; C3 2000-02-29 accepted, 1900-02-29 rejected; C4 invalid month/day/hour and extra colon rejected; C5 Unicode fraction and seven digits rejected without panic; C6 duplicate suffix rejected; C7 overflow returns error in debug and release; C8 checked format/parse roundtrip for supported range; C9 fuzz arbitrary UTF-8 with no panic; C10 clock rollback integration denies expired grants. Unit/property/fuzz tests and consumer migration required before D4; exact consumers and canonical common time types not yet audited.
