# File companion: close_report.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A total that could not be read is "could not check", never "in order" and never a gap. Since 2026-12-27 | `a total nobody could read is not a ledger in order` in `apps/flutter/test/features/close/books_in_order_test.dart` |

**Exact source:** [apps/flutter/lib/features/close/data/close_report.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/close/data/close_report.dart)

**Git blob:** `b3d4fa6c077b1fdba127b9edd23c0c51a7f28a63` · 6908 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Close report draft count versus qualified posting

### Ownership

This file owns Classify known drafts and preserve the difference between unknown and verified posting evidence.

### Does not own

This file does not own Actually closing periods, posting or retrying journals, or inferring owner acceptance.

### Invariants

Current drafts check counts exact status draft and labels all remaining entries posted; a non-draft status or absent status is not proof of a posted record. Preserve distinctions and require positive evidence for posted labels.

### Integration

~~~text
Synthetic journal entries, evidence classes and comparison coverage
   ↓
Close report draft count versus qualified posting
   ↓
Read-only close checklist and copy
~~~

### Scalability

Bound read/scan to qualified fixture coverage; a partial snapshot is not all checked.

### Determinism

Use explicit status mapping and same-cut receipts; a missing status never becomes posted through absence.

### Resource safety

No content writes; avoid unnecessary materialization of complete history and preserve cancellation.

### Errors

Unknown list, unknown status, missing receipt and known draft must all remain diagnostically distinct.

### Serialization

Keep legacy CloseItem and text for existing consumers; store independent classification or grade for qualified labels.

### Testing

**Proposed; NotRun.** Supply one draft, one explicitly posted item with qualified receipt, and one record with no status. Check counted draft and decline the all-posted assertion after removing only the draft.
