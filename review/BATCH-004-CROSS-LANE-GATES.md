# Batch 4 joint qualification cases

All cases are proposed and NotRun. Run against pinned implementation, applied configuration and independent owner oracle. Stamp fixtures with tenant, Book, actor/device incarnation, operation and prior revision without exposing unnecessary identity or secret data.

| Case | Trigger and interruption | Required evidence |
|---|---|---|
| Sync-1 | Collect a complete Book change set; receiver durably stages two members, disconnects during the third, then restarts. | Retained staged members are verified but no owner receipt or applied-frontier movement exists. Missing member resumes under exact manifest; application then resolves to the same original group ID. |
| Sync-2 | Ledger Core commits exact intent while the acknowledgement is lost. Resume across re-enrollment and perform independently authorized status resolution. | No credential inheritance. Original receipt proves one financial effect; queued status alone does not clear pending or authorize disclosure. |
| Sync-3 | Restore one projection with receipt for 2 but unresolved 1, then move retention horizon. | Applied frontier stays below the gap. Recovery pin preserves evidence; compaction verification refuses a snapshot that drops the missing dependency. |
| Sync-4 | Workflow starts under edition 3 and runtime lease generation 8. Device reconnects under generation 9 after a remote effect may have committed. | Stale worker cannot mutate progress. Edition does not drift to 4; workflow resolves original owner receipt before assigning any distinct business attempt. |
| Sync-5 | Unfinished offline Document upload and device revocation coincide; audit reviewer has separately qualified read access to the outcome only. | No publication from partial upload, no unauthorized bytes or sensitive diagnostics, and review sees a qualified disposition reference only. |
| Sync-6 | Book ownership changes while an earlier replica has staged work for it; compare partial view and owner's complete cut. | Old authority cannot publish; new enrolment cannot inherit old pending effects implicitly. Equal local counters are not convergence proof. Approved owner disposition is explicit per unresolved record. |

Build order: qualify immutable scoped identity and staging before transport; then protect admission, replay and owner reconciliation; then prove restore, migration and exact feature preservation; finally qualify individual profiles using executed fixtures. No protected release based only on packet acknowledgement, a signature, an old compatibility flag, or successful test in a different profile. The original TRUST archive and governing Security contract remain separate review prerequisites.
