# Lifecycle and correction file contracts — 109

Proposed allocations, not implemented Rust. All inputs use declared upstream types or references; no consumer dispatch.

## src/engine/lifecycle.rs
- Owns: Decision transition eligibility.
- Inputs: decision revision, prior state, evidence and receipt reference.
- Outputs: eligible transition or explicit conflict.
- Boundary: Never mutate ledger or own workflow scheduling.
- Legacy investigation anchors: ledger_book, revenue_recognition; not certified function mappings.
- Acceptance: Approval alone cannot yield committed state.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.

## src/engine/correction_decision.rs
- Owns: Error versus estimate versus policy change classification.
- Inputs: original decision, corrected facts, effective policy.
- Outputs: correction classification and linked intent request.
- Boundary: treatments/corrections constructs treatment; core validates effects.
- Legacy investigation anchors: suspense, bad_debts, accruals; not certified function mappings.
- Acceptance: Repeated correction identity cannot create a second effect.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.

## src/temporal/restatement.rs
- Owns: Historical comparative restatement semantics.
- Inputs: original snapshot, correction decision, applicable framework.
- Outputs: restated view with original reference.
- Boundary: No historical ledger rewrite; statements/comparatives consumes view.
- Legacy investigation anchors: balance_sheet, ifrs_reports; not certified function mappings.
- Acceptance: Original issued statement remains reproducible.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.

## src/policy/subsequent_events.rs
- Owns: Adjusting versus non-adjusting event decision.
- Inputs: reporting date, authorisation date, event evidence.
- Outputs: adjustment or disclosure decision or indeterminate.
- Boundary: Common dates; no event transport.
- Legacy investigation anchors: ifrs_reports, periods; not certified function mappings.
- Acceptance: Missing evidence of reporting-date condition is indeterminate.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.

## src/policy/going_concern.rs
- Owns: Accounting basis selection.
- Inputs: approved assessment, policy revision, evidence.
- Outputs: basis and disclosure requirements.
- Boundary: No independent risk model or forecasts.
- Legacy investigation anchors: standards, ifrs_reports; not certified function mappings.
- Acceptance: Unapproved assessment cannot silently change basis.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.

## src/compatibility/cutover.rs
- Owns: Accounting migration eligibility.
- Inputs: legacy mapping, verified fixtures, caller evidence, dependency status.
- Outputs: cutover eligibility or blockers.
- Boundary: No deployment orchestration or storage migration engine.
- Legacy investigation anchors: lib.rs and all legacy modules; not certified function mappings.
- Acceptance: Unresolved caller or missing receipt contract blocks retirement.
- Failure: missing evidence or incompatible revision returns explicit unresolved outcome, without posting.
