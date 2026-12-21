# File companion: generated_plugin_registrant.cc

**Exact source:** [apps/flutter/linux/flutter/generated_plugin_registrant.cc](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/linux/flutter/generated_plugin_registrant.cc)

**Git blob:** `a81c4d4a13dc92561672f37acdbbba8fdac8a651` · 695 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Use the generated native registration units paired with the locked plugin metadata, rather than manually adjusting the generated list.

## Proposed acceptance (NotRun)

Regenerate into a disposable build fixture and compare scoped plugin registrations with compile-time package list. A missing generated registration blocks the comparison without implying a runtime startup success.
