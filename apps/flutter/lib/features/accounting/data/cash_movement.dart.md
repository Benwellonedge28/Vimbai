# File companion: cash_movement.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/cash_movement.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/cash_movement.dart)

**Git blob:** `c2c75f341c30526de961a0e41ac5d463801a2f07` · 6886 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Tie cash agreement to comparable complete cut

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c2c75f341c30526de961a0e41ac5d463801a2f07`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting read adapter

**Typed input and preconditions:** Exact Money, cut, coverage and independent cash basis; existing absent agreement bool becomes false.

**Required result:** Qualified CashRead carries exact amounts and Agreement or Disagreement or Unavailable distinct

**Failure/no-effect boundary:** Do not replace absent amount with zero or infer verified close

**Acceptance cases (NotRun):**

- B107-20-A: Complete posted 100+30−20=110 round-trips exactly
- B107-20-B: Absent cash-book total leaves agreement unavailable


## Reconciled implementation contract: Cash movement activity versus a net zero

### Ownership

This file owns Own the local Flutter cash movement activity versus a net zero boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

MovementVerdict uses zero net plus non-zero section net to distinguish stoodStill from nothingMoved. Offset within one section can yield zero section net despite activity. The qualified history must preserve gross observation or coverage before saying nothing moved.

### Integration

~~~text
Synthetic signed cash observations and same-cut sections
   ↓
Cash movement activity versus a net zero
   ↓
Read-only cash flow statement
~~~

### Scalability

Track bounded gross-observation coverage independently from net sections.

### Determinism

Compare exact signed amounts and pinned period; zero net never supplies input coverage.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Retain exact opening, closing, section nets and legacy verdict; independent activity or missing status belongs in a qualified view.

### Testing

**Proposed; NotRun.** In one section record exact 10 in and 10 out; net remains zero but show observed movement. With missing observations, show unknown rather than no movement.
