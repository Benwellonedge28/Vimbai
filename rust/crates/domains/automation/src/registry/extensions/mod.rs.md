# Ownership

This file owns the registry / extensions module surface contract for Automation `registry/extensions`. The planned target `src/registry/extensions/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 604.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 604 for `rust/crates/domains/automation/src/registry/extensions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `book_extension.rs`, `custom_capability.rs`, `industry_extension.rs`, `organisation_extension.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: book_extension.rs, custom_capability.rs, industry_extension.rs, organisation_extension.rs. The facade keeps organisation, Book, industry and explicitly custom extension classes distinct. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `book_extension.rs.md`, `custom_capability.rs.md`, `industry_extension.rs.md`, `organisation_extension.rs.md`.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
registry / extensions module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible registry / extensions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Four metadata descriptors list those extension classes. Two extensions sharing display name but differing class remain distinct.

Case trace: [j](../../../AUTOMATION-ACCEPTANCE-163.md#j).

Apply [J](../../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
