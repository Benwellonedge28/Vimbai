# File companion: project.pbxproj

**Exact source:** [apps/flutter/ios/Runner.xcodeproj/project.pbxproj](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/ios/Runner.xcodeproj/project.pbxproj)

**Git blob:** `5819c525da724de52ec257248df80e8310fb19e1` · 25791 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/ios/Runner.xcodeproj/project.pbxproj`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/ios/Runner.xcodeproj/project.pbxproj). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Observed pinned source `apps/flutter/ios/Runner.xcodeproj/project.pbxproj:16` (`Main.storyboard in Resources`): The iOS target lists the main storyboard as a build resource.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Reconciliation rule: Project resource inventory must retain the storyboard's target membership independently of test target and plugin build inventories; metadata review does not qualify an app artifact.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/ios/Runner.xcodeproj/project.pbxproj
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

File-specific proposed acceptance (NotRun): In a synthetic project inventory with one Runner storyboard and one RunnerTests source, classify resource and test input separately; a missing storyboard entry leaves build evidence incomplete.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0032 · apps/flutter/ios/Runner.xcodeproj/project.pbxproj

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/ios/Runner.xcodeproj/project.pbxproj) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/ios/Runner.xcodeproj/project.pbxproj.md)

Source Git blob: 5819c525da724de52ec257248df80e8310fb19e1. Companion SHA-256: c4c586b6f6cd1c1b11d4d632611bfb068f25f5f8bd014175feae5cae2f0daa7c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/ios/Runner.xcodeproj/project.pbxproj#L1)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
