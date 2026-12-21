# File companion: bank_accounts_page.dart

**Exact source:** [apps/flutter/lib/features/banking/presentation/bank_accounts_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/presentation/bank_accounts_page.dart)

**Git blob:** `2bc74367b1c65f8f6c94106e04e4f18ae76b0ce5` · 10673 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Connecting configures a Book-specific account record and disconnecting only removes its Book connection; neither changes journal entries or proves external financial access. Confirm dialogs, acknowledgments and refresh must remain tied to the connection ID and captured Book, not the reusable display label.

## Proposed acceptance (NotRun)

Seed Books A and B each containing a bank connection labeled Current plus one historical entry. Disconnect A's connection after explicit confirmation and verify one A-scoped service request, unchanged A historical entry, and no B mutation. A late A refresh after switching to B must not remove or relabel B's connection.
