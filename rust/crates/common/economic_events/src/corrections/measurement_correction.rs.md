## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `corrections/duplicate_resolution.rs`; the rest waits for a user that needs it.

<!-- As-of measurement correction; planned design only, no implementation claimed. -->

# Ownership

This file owns recording corrected measurement independently of original value.

# Does not own

This file does not own confirming delivery or mutating old source evidence.

# Invariants

Past knowledge retains original quantity; the corrected cutoff qualifies successor only.

# Integration

~~~text
Original and qualified correction
   ↓
As-of measurement correction
   ↓
Historical records and commitment balance
~~~

# Scalability

Page exact scoped revisions.

# Determinism

Pin applicable and recorded times separately.

# Resource safety

Check compatible units before comparing.

# Errors

IncompatibleMeasure, MissingOriginal and InvalidCutoff differ.

# Serialization

Record original/corrected quantities and cutoffs independently.

# Testing

**Proposed; NotRun.** Old cutoff six accepted/four remaining; new five/five.
