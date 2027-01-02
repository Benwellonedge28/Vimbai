<!-- Accounting recognition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/recognition/mod.rs` responsibility in the Accounting design. Dispatch recognition family using the approved applicability result; absent rules return PendingConfiguration rather than an invented default candidate. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `FactId, TreatmentDecisionId, ApplicablePeriod, RecognisedCut, Money` before evaluation. Dispatch recognition family using the approved applicability result; absent rules return PendingConfiguration rather than an invented default candidate. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved source facts and previously recognized effects
   ↓
Accounting recognition contract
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

**Proposed; NotRun.** **Original recognition replay / NotRun.** Replay the same qualified compensation or obligation twice using the same scope, fact revision and effect identity. Recover the original result; a conflicting amount produces a conflict, not a second charge. Separate synthetic fixture: A fact consumed in P1 is recorded in P2; retain the two periods separately and require a qualifying decision before labeling either cut recognized.

## As built, 2027-01-02

Built in `principles/recognition.rs`. Tested by `a_replay_returns_the_original_and_a_different_amount_conflicts`.
