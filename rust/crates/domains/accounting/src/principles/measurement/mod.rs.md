<!-- Accounting measurement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/measurement/mod.rs` responsibility in the Accounting design. Resolve selected basis and typed money evidence via owner-provided valuation inputs; give no value when the measured basis is unsupported. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `MeasurementBasisId, Money, UnitId, ValuationCut, AssumptionRevision` before evaluation. Resolve selected basis and typed money evidence via owner-provided valuation inputs; give no value when the measured basis is unsupported. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Accepted measurement inputs and approved basis
   ↓
Accounting measurement contract
   ↓
Qualified carrying or presentation input
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `MissingMeasurement or IncompatibleUnits` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `MeasurementBasisId, Money, UnitId, ValuationCut, AssumptionRevision` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Zero versus missing / NotRun.** One admitted value is USD 0. Another is absent. The first remains a measured zero; the second stays unresolved. Reject combining USD and EUR measurements without a qualified conversion cut. Separate synthetic fixture: An exact USD100 source measurement is admitted at cut R1. Substitute EUR100 from another measurement basis and keep native amount records intact; report incompatible rather than adopting USD100.

## As built, 2027-01-02

Built in `principles/measurement.rs`. Tested by `zero_is_measured_and_missing_is_not`.
