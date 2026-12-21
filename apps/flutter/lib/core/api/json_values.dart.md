# File companion: json_values.dart

**Exact source:** [apps/flutter/lib/core/api/json_values.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/json_values.dart)

**Git blob:** `1f813b8009f2ba50f95f4789e8030e10f9de54fb` · 778 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep compatibility flags separate from evidence

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1f813b8009f2ba50f95f4789e8030e10f9de54fb`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Decoder

**Typed input and preconditions:** Source encoding and policy; legacy accepts nonzero num as true and selected strings.

**Required result:** Versioned protected Boolean codec admits exact bool or SQLite integer 0/1 where declared

**Failure/no-effect boundary:** Unsupported, absent and false remain separate; none grants confirmation

**Acceptance cases (NotRun):**

- B107-02-A: Legacy 2 maps true but protected 2 is Invalid
- B107-02-B: Canonical 0 remains false and null remains missing


## Reconciled implementation contract: Legacy flag decoding versus explicit unknown

### Ownership

This file owns Own the local Flutter legacy flag decoding versus explicit unknown boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

Legacy decoding maps any nonzero numeric value to true, recognized 1/0 and true/false strings to values, and an unknown form to null. Qualified historical status must retain unsupported source evidence rather than promoting a noncanonical number to synced, applied, or posted.

### Integration

~~~text
Synthetic stored shape plus declared legacy format
   ↓
Legacy flag decoding versus explicit unknown
   ↓
Local history indicator
~~~

### Scalability

Read only bounded primitive values.

### Determinism

Version accepted flag encodings; never use flag presence alone as owner evidence.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve legacy numeric and boolean decoding for existing callers; a separate qualified read retains canonical value, original encoding and parse grade.

### Testing

**Proposed; NotRun.** Assert true, false, 1, 0, 2, null, and unknown text. Legacy 2 remains true only in its compatibility path; otherwise it is unsupported and never posted.
