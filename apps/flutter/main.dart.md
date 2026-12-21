# File companion: main.dart

**Exact source:** [apps/flutter/main.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/main.dart)

**Git blob:** `993771e5d11c9a95e2ce027ce814183a5365538a` · 199 bytes · mode `100644`

**Profile and scope:** Mobile entry/config. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](FLUTTER-DESIGN.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/main.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/main.dart). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Observed pinned source (line 2, `// The real entrypoint for the mobile client is lib/main.dart.`): This source file consists entirely of three comments describing a legacy draft, and contains no executable bootstrap.

Reconciliation rule: Retain this legacy reference as non-executable documentation and ensure packaging and examples name lib/main.dart as the Flutter executable entrypoint; do not promote the legacy stub to an alternative runtime.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/main.dart
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Check a synthetic manifest that names apps/flutter/main.dart as executable and a second that identifies apps/flutter/lib/main.dart: the first is rejected as reference-only; the second resolves the existing app entrypoint.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0259 · apps/flutter/main.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/main.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/main.dart.md)

Source Git blob: 993771e5d11c9a95e2ce027ce814183a5365538a. Companion SHA-256: c1e5b7b66fcf4d4c90c8b6d10e6166d0c8cc724f97c7510639fee769c52a9b5e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/main.dart#L1)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
