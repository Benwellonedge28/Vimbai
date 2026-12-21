# Ownership

This file owns stationary combustion for Environmental.

Exact repository placement verified against [pinned master](../../../ENVIRONMENTAL-DESIGN.md) line 685 for `rust/crates/domains/environmental/src/emissions/scope_1/stationary_combustion.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 685 specifies src/emissions/scope_1/stationary_combustion.rs.

Required behavior: Use supported stationary activity and corresponding versioned factor with category and unit alignment; no inference from spend alone.

Reconciliation rule: Stationary measurement and factor descriptors carry physical unit and factor revision separately from cost evidence; a missing measured quantity cannot become a quantity derived from expense.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
stationary combustion for Environmental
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

File-specific proposed acceptance (NotRun): Fixture S1 records a measured quantity and factor edition F1, while S2 has only a cost record. S1 retains its typed physical observation and S2 remains missing measurement.

Case trace: EC69-07 (preserved original local case).

EC69-07 (NotRun): Apply two exact synthetic factors, 0.40 and 0.35 kg per kWh, to same 100 kWh for original and restatement. Expected: Report exactly 40 and 35 kg on their respective versions, with explicit factor unit and no automatic currency or CO2e conversion.


---



### Revision 69: Stationary Combustion

**Planned; NotRun.** `src/emissions/scope_1/stationary_combustion.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 685).

Use supported stationary activity and corresponding versioned factor with category and unit alignment; no inference from spend alone.

Acceptance: EC69-07 (NotRun): Apply two exact synthetic factors, 0.40 and 0.35 kg per kWh, to same 100 kWh for original and restatement. Expected: Report exactly 40 and 35 kg on their respective versions, with explicit factor unit and no automatic currency or CO2e conversion.
