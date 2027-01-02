<!-- Accounting assessment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/standards/compliance/assessment.rs` responsibility in the Accounting design. Combine row-level findings under one assessment revision and population; one unchecked mandatory requirement prevents Pass. The Rust file is not present at the pinned baseline. Standards implementation at 2187ba1: configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `AssessmentId, RequirementId, EditionId, EvidenceCut, Disposition` before evaluation. Combine row-level findings under one assessment revision and population; one unchecked mandatory requirement prevents Pass. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Selected effective requirements and qualified evidence inventory
   ↓
Accounting assessment contract
   ↓
Draft assessment or governed release input
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `NotEvaluated or EvidenceMismatch` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `AssessmentId, RequirementId, EditionId, EvidenceCut, Disposition` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Incomplete assessment / NotRun.** Two mandatory requirements are expected and only one has qualified evidence. Output one verified result, one NotEvaluated and overall Incomplete, even if the legacy API reports two passes. A second receipt with the wrong Book still does not complete the missing result. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped assessment evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `standards/compliance/assessment.rs`. Tested by `one_unchecked_mandatory_requirement_leaves_it_incomplete`.
