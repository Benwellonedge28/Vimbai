# Ownership

This file owns the proposed `preventive::combined_triggers::earliest_due` maintenance boundary, with implementation planned at `src/preventive/combined_triggers/earliest_due.rs`.

Exact repository placement verified against pinned master line 1083; planned design only, not implementation evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Choose earliest qualifying due occurrence and preserve coupled triggers and unknown input. Do not reset recurrence from submission or unqualified completion.

Reconciliation rule: Preserve separately attested due descriptors and explicit missing values without generating underlying measurement policy.

# Integration

```text
qualified usage observations and approved service rules
   ↓
preventive::combined_triggers::earliest_due
   ↓
Maintenance due assessment and proposed job
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish ReadingStale / DueUnresolved. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `meter_id, scoped_object, observation_cut, unit, recurrence_edition`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): Office printer plan cites calendar due June 2 and second descriptor absent; do not treat absent as January 1.

See [S06](../../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s06). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
