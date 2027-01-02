<!-- Accounting amortised cost contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/measurement/amortised_cost.rs` responsibility in the Accounting design. Select authorized rate and cash-flow basis and bind amount roll-forward to precise effective intervals. Never silently substitute nominal rate or assume an absent payment. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `MeasurementBasisId, Money, UnitId, ValuationCut, AssumptionRevision` before evaluation. Select authorized rate and cash-flow basis and bind amount roll-forward to precise effective intervals. Never silently substitute nominal rate or assume an absent payment. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Accepted measurement inputs and approved basis
   ↓
Accounting amortised cost contract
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

**Proposed; NotRun.** **Zero versus missing / NotRun.** One admitted value is USD 0. Another is absent. The first remains a measured zero; the second stays unresolved. Reject combining USD and EUR measurements without a qualified conversion cut. Separate synthetic fixture: Compare an explicit exact zero amortised cost from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.

## As built, 2027-01-02

Built in `principles/measurement/amortised_cost.rs`. Tested by `an_absent_payment_is_not_assumed`.
