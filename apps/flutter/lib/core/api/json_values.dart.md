# File companion: json_values.dart

**Exact source:** [apps/flutter/lib/core/api/json_values.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/json_values.dart)

**Git blob:** `1f813b8009f2ba50f95f4789e8030e10f9de54fb` · 778 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep compatibility flags separate from evidence

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1f813b8009f2ba50f95f4789e8030e10f9de54fb`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Decoder

**Typed input and preconditions:** Source encoding and policy; legacy accepts nonzero num as true and selected strings.

**Required result:** Versioned protected Boolean codec admits exact bool or SQLite integer 0/1 where declared

**Failure/no-effect boundary:** Unsupported, absent and false remain separate; none grants confirmation

**Acceptance cases (NotRun):**

- B107-02-A: Legacy 2 maps true but protected 2 is Invalid
- B107-02-B: Canonical 0 remains false and null remains missing
