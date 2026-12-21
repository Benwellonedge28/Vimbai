# File companion: styles.xml

**Exact source:** [apps/flutter/android/app/src/main/res/values-night/styles.xml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/app/src/main/res/values-night/styles.xml)

**Git blob:** `06952be745f9fa6fa75196e830d9578eb2ee631d` · 995 bytes · mode `100644`

**Profile and scope:** Native/package Flutter. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`apps/flutter/android/app/src/main/res/values-night/styles.xml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/app/src/main/res/values-night/styles.xml). Start at the pinned review anchor **resources**, line 2; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Preserve night-qualified startup and normal theme identities independently from light variants; a dark appearance setting must not collapse the two lifecycle themes.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/android/app/src/main/res/values-night/styles.xml
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

Pinned source at [apps/flutter/android/app/src/main/res/values-night/styles.xml:4](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/android/app/src/main/res/values-night/styles.xml#L4): The night-qualified LaunchTheme uses the black theme parent and NormalTheme uses the black parent with the theme background. (source inspection only).

File-specific proposed acceptance (NotRun): In a synthetic night-mode launch fixture, select the night LaunchTheme and observe the separately defined night NormalTheme on transition; ensure both style references resolve without putting documentation into res.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0022 · apps/flutter/android/app/src/main/res/values-night/styles.xml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/app/src/main/res/values-night/styles.xml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/docs/resource-contracts/values-night/styles.xml.md)

Source Git blob: 06952be745f9fa6fa75196e830d9578eb2ee631d. Companion SHA-256: 686425d6563b778ff5ebc7b9183fd535e2d0646d7dc2f83a203318e9cb1c60cd.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [resources, L2](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/app/src/main/res/values-night/styles.xml#L2)
- [style, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/app/src/main/res/values-night/styles.xml#L4)
- [item, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/android/app/src/main/res/values-night/styles.xml#L7)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
