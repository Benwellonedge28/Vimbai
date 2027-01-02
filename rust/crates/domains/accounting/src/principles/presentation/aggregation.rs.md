<!-- Accounting aggregation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/presentation/aggregation.rs` responsibility in the Accounting design. Combine only amounts sharing declared scope, basis and units. Retain material breakdown and avoid double counting a record under multiple dimensions. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `ReportCut, PresentationRuleId, MeasurementBasisId, EvidenceRef` before evaluation. Combine only amounts sharing declared scope, basis and units. Retain material breakdown and avoid double counting a record under multiple dimensions. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Qualified ledger and policy disclosures
   ↓
Accounting aggregation contract
   ↓
Versioned statement basis and disclosures
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `UnqualifiedCut or MissingDisclosure` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `ReportCut, PresentationRuleId, MeasurementBasisId, EvidenceRef` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Gross versus net / NotRun.** Two eligible-looking gross positions of USD 100 and USD 80 without explicit offsetting evidence stay presented gross on the qualified cut. Preserve both references when later approved policy permits a USD 20 net display. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped aggregation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `principles/presentation/aggregation.rs`. Tested by `a_record_under_two_dimensions_counts_once`.
