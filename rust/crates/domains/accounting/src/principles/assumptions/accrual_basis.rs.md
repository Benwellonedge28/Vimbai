<!-- Accounting accrual basis contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/assumptions/accrual_basis.rs` responsibility in the Accounting design. Use the authorized obligation or performance date to determine recognition period irrespective of cash receipt. Preserve settlement date separately; a changed service date produces a linked correction. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `BookScope, BasisId, EffectiveRange, EvidenceSnapshot` before evaluation. Use the authorized obligation or performance date to determine recognition period irrespective of cash receipt. Preserve settlement date separately; a changed service date produces a linked correction. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Authorized accounting basis, facts and issuer evidence
   ↓
Accounting accrual basis contract
   ↓
Recognition and reporting basis
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `UnqualifiedBasis or ScopeMismatch` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `BookScope, BasisId, EffectiveRange, EvidenceSnapshot` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Basis and timing / NotRun.** A qualified USD 120 January service invoice is paid in February. Under the fixture accrual basis, recognition is in January; the approved cash-basis view reflects the independently verified February outflow. Neither changes the other view or leaks personal Book transactions. Separate synthetic fixture: Compare an explicit exact zero accrual basis from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.

## As built, 2027-01-02

Built in `principles/assumptions/accrual_basis.rs`. Tested by `a_january_service_paid_in_february_is_january`.
