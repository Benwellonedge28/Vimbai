# File companion: Cargo.lock

**Exact source:** [rust/Cargo.lock](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/Cargo.lock)

**Git blob:** `1d147db75fcb65c1960908dc1410cc164df41c9f` · 106303 bytes · mode `100644`

**Profile and scope:** Lockfile. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Implementation upgrade

Review the exact locked package identity including version and source rather than a name-only list. Readiness must not rewrite the lock automatically; any intentional resolution change carries its own reviewed baseline.

## Proposed acceptance (NotRun)

Given two resolved entries with equal names and different versions or sources, keep both in change evidence. Attempt an offline locked validation with one required artifact absent; report blocked rather than rewriting the lock or treating it as a successful build.
