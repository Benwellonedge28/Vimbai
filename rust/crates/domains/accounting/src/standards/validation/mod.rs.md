# Ownership

This file owns the planned `src/standards/validation/mod.rs` responsibility in the [Accounting design](../../../ACCOUNTING-DESIGN.md). Run typed validation and report malformed, incomplete, contradictory or unqualified states without adopting policy.

The Rust file is not present at the pinned baseline.

Exact repository placement verified against [pinned master](../../../ACCOUNTING-DESIGN.md) line 492 for `rust/crates/domains/accounting/src/standards/validation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority.

# Invariants

Validate scoped `AssessmentId, RequirementId, EditionId, EvidenceCut, Disposition` before evaluation. Run typed validation and report malformed, incomplete, contradictory or unqualified states without adopting policy. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

Reconciliation rule: validation reader retains malformed/incomplete versus supplied assessment result metadata independently of authority; direct owner interfaces are exactly completeness.rs, consistency.rs, rule_conflicts.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `completeness.rs.md`, `consistency.rs.md`, `rule_conflicts.rs.md`.

# Integration

```text
Selected effective requirements and qualified evidence inventory
   ↓
Accounting standards/validation/mod
   ↓
Draft assessment or governed release input
```

Evaluate and record the evidence cut without mutating source facts. Callers must explicitly request assessment or treatment; catalog lookup cannot authorize either.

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

File-specific proposed acceptance (NotRun): Two fixture records have same assessment title; one incomplete and another completed reference, report distinct typed statuses without journal.

Case trace: [acc106-08](../../../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-08).

Run [ACC106-08](../../../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-08) and a focused positive/negative fixture for the file rule: Run typed validation and report malformed, incomplete, contradictory or unqualified states without adopting policy. Assert which approved revision and evidence produced the decision and that no unqualified journal or filing occurred. These are proposed tests, not baseline behavior.

## As built, 2027-01-02

Built in `standards/validation.rs`. Tested by `problems_are_typed`.
