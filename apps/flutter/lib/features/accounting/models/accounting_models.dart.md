# File companion: accounting_models.dart

**Exact source:** [apps/flutter/lib/features/accounting/models/accounting_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/models/accounting_models.dart)

**Git blob:** `0352b8e4c103a6302c72815cfc12222dbbe15d6b` · 17503 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Qualify exact money without rewriting old keys

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0352b8e4c103a6302c72815cfc12222dbbe15d6b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Model codec and accounting evidence owner

**Typed input and preconditions:** Exact amount string, native currency, basis and scale; existing serializers use typed amount codecs.

**Required result:** Return Known, Missing or Invalid while preserving original-compatible field names; protected sums require coverage

**Failure/no-effect boundary:** No floating coercion or silent default on protected path

**Acceptance cases (NotRun):**

- B107-27-A: Large admissible decimal round-trips exactly
- B107-27-B: Null, malformed and explicit zero remain three distinct observations


## Implementation upgrade

The declaration of AccountUpdate.currentBalance is a nullable exact-amount field, separate from JournalLine amounts and sync state. A scoped account update must preserve explicit exact zero as a supplied balance request and keep omitted balance as no change; decoding a legacy null must not create a zero balance adjustment or imply journal posting.

## Proposed acceptance (NotRun)

Construct otherwise identical metadata-only AccountUpdate and one with ExactAmount.zero. Pass each to a fake receiving port and assert the first has no balance-update intent while the second contains explicit exact zero under currentBalance. Neither creates a journal entry, and the metadata-only update leaves the prior measured balance USD17 unchanged.
