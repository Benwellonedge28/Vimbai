<!-- Incomplete capture range blocks qualified extraction; planned design only, no implementation claimed. -->

# Ownership

This file owns progress and immutable observations for exact source ranges.

# Does not own

This file does not own byte custody, declaring approval or inferring missing pages.

# Invariants

Bind exact range and source/extractor editions per checkpoint. Intermediate observations form pending review, not complete extraction. Reuse only verified ranges of same source; changed source invalidates previous cursor.

# Integration

~~~text
Checked staging ranges and extractor profile
   ↓
Incomplete capture range blocks qualified extraction
   ↓
Multimodal review
~~~

# Scalability

Bound incremental work and report both stream and observation coverage.

# Determinism

Pin edition, offsets and extractor.

# Resource safety

No auto approval or posting; missing page is not blank.

# Errors

SourceRangeMissing, CheckpointStale, ExtractionIncomplete.

# Serialization

Source/edition, checked ranges, extractor revision and observation result.

# Testing

**Proposed; NotRun.** Pages 1–2 retained, 3 lost: only request 3; before recovery full extraction is incomplete.
