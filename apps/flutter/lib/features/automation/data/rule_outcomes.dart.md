# File companion: rule_outcomes.dart

**Exact source:** [apps/flutter/lib/features/automation/data/rule_outcomes.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/automation/data/rule_outcomes.dart)

**Git blob:** `0411598e719bde49fa6bce2ce3eaf0f4e773705b` · 8793 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/automation/data/rule_outcomes.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart). Start at the pinned review anchor **class RunStep**, line 18; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

The read model must distinguish an explicitly complete empty execution record list from invalid or incomplete data, preserving original run ids and ordered coverage.

# Integration

```text
scoped command, original key and immutable request
   ↓
apps/flutter/lib/features/automation/data/rule_outcomes.dart
   ↓
effect owner or authorized recovery reader
```

# Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

# Serialization

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

# Testing

Pinned source at [apps/flutter/lib/features/automation/data/rule_outcomes.dart:188](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/features/automation/data/rule_outcomes.dart#L188): The current list decoder returns an empty list for a non-list response and sorts decoded runs by displayed day. (source inspection only).

File-specific proposed acceptance (NotRun): Return a synthetic complete empty list, then an invalid non-list response; only the first is a verified empty history. The invalid response exposes incomplete/read-error state without dispatch.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0105 · apps/flutter/lib/features/automation/data/rule_outcomes.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart.md)

Source Git blob: 0411598e719bde49fa6bce2ce3eaf0f4e773705b. Companion SHA-256: 5d44111c24167ba25cdc5231ca03306b775b867c25cca90fbe6619cd3f966a58.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class RunStep, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart#L18)
- [class RuleRun, L89](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart#L89)
- [class RuleOutcomesService, L155](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/automation/data/rule_outcomes.dart#L155)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
