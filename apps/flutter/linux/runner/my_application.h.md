# File companion: my_application.h

**Exact source:** [apps/flutter/linux/runner/my_application.h](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/runner/my_application.h)

**Git blob:** `db16367a77d061e7c4b63e46b8aea134ade776d4` · 451 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve public declarations and type identity at the boundary consumed by runner main without adding runtime behavior to the header.

## Proposed acceptance (NotRun)

Compile a minimal isolated translation unit that includes the header and typechecks the declared constructor and application type. An include-only success is not execution of GTK.
