# Implementation dependency order — 110

This is a proposed dependency schedule, not evidence of compiled interfaces.

| Stage | Deliverable | Blocking evidence | Exit gate |
|---|---|---|---|
| A | Existing API and caller inventory | Pinned source and workspace callers | Every exported function mapped, including reexports and feature-gated calls |
| B | Canonical ports and neutral API | Declared Common, Calculations, Core, Services and adapter contracts | Missing interfaces recorded; no invented signatures |
| C | Policy and temporal selection | Verified version and snapshot contracts | Replay and conflicting applicability tests |
| D | Recognition, identity and treatment | A–C | Same occurrence across consumers yields one recognition identity; policy revision alone cannot create another effect |
| E | Posting intent and execution | B–D | Core validation, atomic adapter receipt and unknown-outcome resolution |
| F | Specialised treatments and perspectives | D–E | Legacy fixtures, cross-perspective nonduplication |
| G | Statements and historical reporting | B–F | Consistent snapshots, completeness, exact reconciliation |
| H | Compatibility and cutover | A–G | All callers compile, rollback rehearsal, deliberate defect corrections documented |

A and B can proceed concurrently; policy and temporal work can proceed independently once their ports are agreed. Treatment and statement fixture preparation can proceed before implementation. No production cutover while any authority or receipt gate is unresolved.

## Identity regression gates
- Same economic occurrence and recognition scope evaluated under policy v1 then v2: no second initial recognition; a justified revision must use a linked correction decision.
- Same occurrence observed by two consumers: one semantic effect; transport operation IDs may differ but cannot bypass recognition uniqueness.
- Distinct legitimate partial recognitions: separate stable effect identities, with cumulative amount and scope validated; retry of either returns original outcome.

These three scenarios are specified, not executed. Caller inventory and upstream interface verification remain open.
