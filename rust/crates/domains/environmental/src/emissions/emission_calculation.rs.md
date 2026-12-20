<!-- Environmental emission calculation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns emission calculation for Environmental.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions; no equipment control, sample acquisition, bioprocess, financial effect, external filing or publication.

# Invariants

Preserve this isolated record and its scoped provenance. Produce activity×factor with exact, dimensionally valid typed values and method provenance. Separate fuel mass and warming-equivalent metrics.

# Integration

~~~text
authorised measurement, supplier or qualified methodology source
   ↓
Environmental emission calculation contract
   ↓
qualified environmental inventory, Reporting or independent assurance consumer
~~~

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

**Proposed; NotRun.** EC69-07 (NotRun): Apply two exact synthetic factors, 0.40 and 0.35 kg per kWh, to same 100 kWh for original and restatement. Expected: Report exactly 40 and 35 kg on their respective versions, with explicit factor unit and no automatic currency or CO2e conversion. Module-specific check: emission calculation evidence preserves source edition and completeness; replay does not authorize an operational action.
