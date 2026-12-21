# Ownership

This file owns Reference Data identifier boundary and dataset-scoped reference semantics. The owning design declares this exact module directory; no additional child file names are specified for it. See [owning design](../../REFERENCE-DATA-DESIGN.md) line 391. The pinned public interface explicitly declares `pub mod identifiers;` at line 2132; line 512 requires reuse of existing Common identifier primitives and lines 493–510 enumerate distinct dataset, version, record and source reference types. No additional child files are asserted. It specifies a planned module contract, not runtime behavior.

# Does not own

This file does not own Common ID generation, statutory identifiers, semantic ownership or record mutation. Independent authoritative components retain their responsibilities.

# Invariants

Dataset, release and record identity are distinct, and display aliases are not identities; use Common identifier primitives without minting a replacement semantic identity.

# Integration

```text
Common typed identity plus dataset metadata
    ↓
identifiers/mod.rs
    ↓
Reference dataset and release lookup
```

Consume only declared owner-local records and independently provided typed observations. No import-time or implicit external action.

# Scalability

No semantic limit is imposed on the number of eligible scoped records. Use configured page and work budgets; continuation preserves source scope, edition and completeness without treating partial results as complete.

# Determinism

For the same scoped references, source edition, reported outcome and completeness marker, produce the same descriptive result; ordering uses stable source references, never display labels or arrival order.

# Resource safety

Use safe Rust and bounded record handling. Do not expose protected payloads, invoke other owners, or repeat uncertain effects. Cancelled reads preserve previously confirmed records.

# Errors

Report missing or unsupported independent evidence as typed unresolved status; invalid descriptors are separate from incomplete reads. Never infer success from omission or expose protected details.

# Serialization

Version the descriptive fields `dataset_ref, release_ref, record_ref, semantic_owner_ref` with source scope and explicit completeness. Preserve identity and historical editions; absent, unknown and confirmed status are distinct. Do not persist credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Synthetic releases R1 and R2 both contain label X for distinct record references. Lookup records distinct release-qualified references; assert no collapse by label and no activation.

No runtime or owner-approval evidence is implied by this design prerequisite.
