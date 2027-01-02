<!-- Accounting liabilities contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/recognition/liabilities.rs` responsibility in the Accounting design. Tie qualifying liability recognition to effective obligation and approved measurement scope; observed payment alone does not establish the original liability. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `FactId, TreatmentDecisionId, ApplicablePeriod, RecognisedCut, Money` before evaluation. Tie qualifying liability recognition to effective obligation and approved measurement scope; observed payment alone does not establish the original liability. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved source facts and previously recognized effects
   ↓
Accounting liabilities contract
   ↓
Accounting intent candidate or pending decision
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `MissingEvidence or EffectConflict` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `FactId, TreatmentDecisionId, ApplicablePeriod, RecognisedCut, Money` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Original recognition replay / NotRun.** Replay the same qualified compensation or obligation twice using the same scope, fact revision and effect identity. Recover the original result; a conflicting amount produces a conflict, not a second charge. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped liabilities evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `principles/recognition/liabilities.rs`. Tested by `a_payment_alone_does_not_make_a_liability`.
