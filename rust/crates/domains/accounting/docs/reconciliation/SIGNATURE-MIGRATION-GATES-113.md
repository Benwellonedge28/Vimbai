# Signature migration gates 113

- Balance sheet: preserve totals, history and latest lookup; require explicit entity scope and consistent snapshots. Ratios delegate generic arithmetic; undefined denominator remains explicit.
- Cash flow schedule: preserve pairing, cumulative flows and recorded investment; distinguish projections from actuals, do not silently pad unknown observations with zero. Preserve initial investment as a separate authoritative value and include it when the selected measure requires it.
- Fund accounting: preserve fund creation, transaction recording, totals and net assets; company_id is a legacy selector, not a mandatory consumer model. Do not duplicate ownership or operational fund registers. Require durable posting evidence before reporting committed effects.
- IFRS reports: preserve create/list/get/notes/approval; approval binds trusted actor, exact revision and applicable policy. Missing report is not an empty report. Document rendering remains outside Accounting.

Acceptance gates: compile existing signatures; test missing investment vs explicit zero; test independent entity scopes; test stale report approval rejection; compare historical results against authoritative snapshots. These gates are unexecuted. No upstream implementation inspected or changed. No caller coverage claimed.
