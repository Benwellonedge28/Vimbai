# Temporal Accounting

## Normative responsibility

Distinguish effective, recording, knowledge and reporting time.

## Integration and behavior

Use authoritative calendar and time primitives; preserve historical revisions and distinguish forecasts from actuals.

## Acceptance criteria

Test late facts, backdated corrections and as-known-at queries.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Batch 105 controlling operational refinement

Record economic effective time, recognition time, authoritative recording time and knowledge cutoff separately. Preserve original policy and evidence versions; corrections create new lineage. Delegate calendar validation to Common.

Proposed allocation: `temporal/as_of.rs; temporal/historical_replay.rs`. Reuse declared upstream contracts; unresolved interfaces are blockers, not permission to duplicate.

Acceptance: Late December fact learned in January is absent from December as-known report but eligible in corrected report. Replay with original knowledge cutoff reproduces original result after policy revision.
