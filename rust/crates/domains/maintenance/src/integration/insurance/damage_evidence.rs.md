<!-- Correlate reported observations by scoped exact serial; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate reported observations by scoped exact serial.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Equal title or count doesn't identify same occurrence

# Integration

~~~text
Qualified owner damage observation and serial
   ↓
Correlate reported observations by scoped exact serial
   ↓
Insurance evidence view
~~~

# Scalability

Index scoped damage evidence references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing damage evidence evidence

# Resource safety

Validate scope and current access before exposing any damage evidence metadata; Safe Rust only

# Errors

Missing, stale or mismatched damage evidence proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped damage evidence reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Two same-title reports with different serials stay distinct
