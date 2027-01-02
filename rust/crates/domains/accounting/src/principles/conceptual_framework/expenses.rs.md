<!-- Accounting expenses contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/conceptual_framework/expenses.rs` responsibility in the Accounting design. Classify evidenced downward result effects separately from owner distributions, liability settlement and capitalization. A payment can reduce an existing liability without creating another expense. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `FactId, EntityScope, FactRevision, EconomicClass, TreatmentRule` before evaluation. Classify evidenced downward result effects separately from owner distributions, liability settlement and capitalization. A payment can reduce an existing liability without creating another expense. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Versioned economic facts (rights, resources and obligations)
   ↓
Accounting expenses contract
   ↓
Accounting classification candidate
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `UnclassifiedFact or ContradictoryEvidence` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `FactId, EntityScope, FactRevision, EconomicClass, TreatmentRule` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Same amount, different meaning / NotRun.** Provide a USD 500 owner contribution and USD 500 qualified earned fee with distinct origins. Classify only the fee as income. Repeat with missing owner evidence; return pending for that line, not revenue. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped expenses evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `principles/conceptual_framework/expenses.rs`. Tested by `settling_a_liability_is_not_another_expense`.
