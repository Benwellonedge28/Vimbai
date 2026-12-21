# File companion: generated_plugin_registrant.cc

**Exact source:** [apps/flutter/windows/flutter/generated_plugin_registrant.cc](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/windows/flutter/generated_plugin_registrant.cc)

**Git blob:** `4b96f64baca723ad738b6b2a0db5f9b50016bca1` · 690 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Use the generator's registration list for the declared Flutter dependency snapshot, tied to the supplied registry instance.

## Proposed acceptance (NotRun)

Regenerate in disposable fixture and compare number and identities of plugin registration calls against locked dependencies. A different dependency snapshot must be reported separately rather than patched into the current generated baseline.
