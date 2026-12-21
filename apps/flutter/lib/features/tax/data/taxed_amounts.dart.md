# File companion: taxed_amounts.dart

**Exact source:** [apps/flutter/lib/features/tax/data/taxed_amounts.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/tax/data/taxed_amounts.dart)

**Git blob:** `a6ae4d901fba2ff518e77e745594fde679d26751` · 3037 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/tax/data/taxed_amounts.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/data/taxed_amounts.dart). Start at the pinned review anchor **class PostingAccount**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Revision 48 source observation at 2187ba166dcc (blob a6ae4d901fba2ff518e77e745594fde679d26751): Client has a separate tax amount model.

Proposed protected behavior: Keep Money exact and label projections; preserve correct distinction of missing and zero.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

The planned account-selection boundary must distinguish missing and ambiguous Book-owned account mappings rather than silently select the first display-name match, and must not decide financial recognition.

# Integration

```text
scoped command, original key and immutable request
   ↓
apps/flutter/lib/features/tax/data/taxed_amounts.dart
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

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

# Testing

Pinned source at [apps/flutter/lib/features/tax/data/taxed_amounts.dart:34](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/features/tax/data/taxed_amounts.dart#L34): The current helper selects the first name containing VAT or tax, including asset accounts, and returns null without a match. (source inspection only).

File-specific proposed acceptance (NotRun): Provide two eligible accounts with the same VAT label, reverse their order, and verify an explicit ambiguous mapping outcome without a posting proposal; preserve exact valid amount checks and single unambiguous legacy behavior.

Proposed acceptance IDs TC04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0223 · apps/flutter/lib/features/tax/data/taxed_amounts.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/data/taxed_amounts.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/data/taxed_amounts.dart.md)

Source Git blob: a6ae4d901fba2ff518e77e745594fde679d26751. Companion SHA-256: 6fb36550666e7bb036835568175c51a1b154c300a5b058d2e6fdee39a2edfca3.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class PostingAccount, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/data/taxed_amounts.dart#L10)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
