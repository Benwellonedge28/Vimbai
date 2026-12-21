# Ownership

This file owns operational waste for Environmental.

Exact repository placement verified against [pinned master](../../../ENVIRONMENTAL-DESIGN.md) line 708 for `rust/crates/domains/environmental/src/emissions/scope_3/operational_waste.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 708 specifies src/emissions/scope_3/operational_waste.rs.

Required behavior: Preserve stream source, treatment category, physical quantity and evidence; receipt of waste is not treatment.

Reconciliation rule: A waste collection receipt and an independently observed treatment record are distinct, even when the weight and stream identity agree.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
operational waste for Environmental
   ↓
qualified environmental inventory, Reporting or independent assurance consumer
```

# Scalability

No semantic limit is imposed on observation, obligation or evidence counts and retained revisions. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, effective and recorded cuts, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable measurement or obligation revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

File-specific proposed acceptance (NotRun): Fixture W1 has collection receipt C1 for 10 kg but no treatment evidence; W2 has distinct treatment observation T2. Only W2 records treatment observation, without inferring an environmental assurance conclusion.

Case trace: EC69-05 (preserved original local case).

EC69-05 (NotRun): Same supplier activity appears in two datasets within one inventory. Expected: Deduplicate qualified equivalents or hold ambiguity for review; other entities retain independent inventories.


---



### Revision 69: Operational Waste

**Planned; NotRun.** `src/emissions/scope_3/operational_waste.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 708).

Preserve stream source, treatment category, physical quantity and evidence; receipt of waste is not treatment.

Acceptance: EC69-05 (NotRun): Same supplier activity appears in two datasets within one inventory. Expected: Deduplicate qualified equivalents or hold ambiguity for review; other entities retain independent inventories.
