# Ownership

This file owns the planned `src/standards/requirements.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Represent rule ID, kind, effective interval and evidence obligations explicitly. Never accept a mandatory rule payload with unspecified qualification criteria.

The Rust file is not present at the pinned baseline.

Exact repository placement verified against [pinned master](../../ACCOUNTING-DESIGN.md) line 455 for `rust/crates/domains/accounting/src/standards/requirements.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority.

# Invariants

Validate scoped `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` before evaluation. Represent rule ID, kind, effective interval and evidence obligations explicitly. Never accept a mandatory rule payload with unspecified qualification criteria. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

Reconciliation rule: The rule descriptor retains ID, edition and evidence obligations explicitly; missing rule criteria remain incomplete rather than treated as an approved assessment.

# Integration

```text
Approved framework editions and jurisdiction classifications
   ↓
Accounting standards/requirements
   ↓
Selected versioned requirement set
```

Evaluate and record the evidence cut without mutating source facts. Callers must explicitly request assessment or treatment; catalog lookup cannot authorize either.

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `PendingConfiguration or RuleConflict` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

File-specific proposed acceptance (NotRun): Synthetic policy rule R1 has an explicit evidence requirement while R2 lacks it; render the second descriptor incomplete without applying either to a ledger record.

Case trace: [acc106-07](../../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07).

Run [ACC106-07](../../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07) and a focused positive/negative fixture for the file rule: Represent rule ID, kind, effective interval and evidence obligations explicitly. Never accept a mandatory rule payload with unspecified qualification criteria. Assert which approved revision and evidence produced the decision and that no unqualified journal or filing occurred. These are proposed tests, not baseline behavior.

## As built, 2027-01-02

Built in `standards/module-requirements.rs`. Tested by `a_mandatory_rule_needs_its_criteria`.
