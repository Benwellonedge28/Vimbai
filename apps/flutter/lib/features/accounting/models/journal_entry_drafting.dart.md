# File companion: journal_entry_drafting.dart

**Exact source:** [apps/flutter/lib/features/accounting/models/journal_entry_drafting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/models/journal_entry_drafting.dart)

**Git blob:** `8a649315972352f3c337af38c36debe3e972fb73` · 2028 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Distinguish requested post from durable journal

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8a649315972352f3c337af38c36debe3e972fb73`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Client draft model; Ledger Services owns post

**Typed input and preconditions:** Draft revision, Intent, OpId, optional acknowledged ledger receipt; pinned request modes map to status words and missing status reads draft.

**Required result:** Keep request serialization for legacy; classify durable result independently

**Failure/no-effect boundary:** Posting intent or response shape cannot assert effect; retry same identity

**Acceptance cases (NotRun):**

- B107-26-A: KeepAsDraft serializes old token without post
- B107-26-B: Post intent with lost response remains unresolved until exact receipt


## Implementation upgrade

The drafting helper owns mapping intent to legacy status only: changing from keepAsDraft to post may change status but must retain the supplied ID, date, line amounts, source module and normalized reference. Null returned status remains a held draft for compatibility, without inferring the engine committed anything.

## Proposed acceptance (NotRun)

Call buildJournalEntry twice with identical ID J1, date and two exact balanced lines, changing only intent. Compare encodings: status draft versus posted is the only changed field, and whitespace-only reference has no nonempty token. Decode a server payload with null status; isHeldAsDraft is true and no transport/cache/ledger receipt is produced by the helper.
