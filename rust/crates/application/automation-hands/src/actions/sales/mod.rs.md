# Ownership

This file owns the planned documentary façade of `src/actions/sales`. Exact source `rust/crates/application/automation-hands/src/actions/sales/mod.rs` appears in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 1125. Master tree direct child closure verified against composed preview:

- [coordinate_approved_fulfilment.rs](coordinate_approved_fulfilment.rs.md)
- [prepare_quotation.rs](prepare_quotation.rs.md)
- [prepare_sales_invoice.rs](prepare_sales_invoice.rs.md)
- [prepare_sales_order.rs](prepare_sales_order.rs.md)
- [process_delivery_confirmation.rs](process_delivery_confirmation.rs.md)
- [process_quotation_acceptance.rs](process_quotation_acceptance.rs.md)
- [process_sales_return.rs](process_sales_return.rs.md)
- [reconcile_sales.rs](reconcile_sales.rs.md)

# Does not own

No runnable module, exports, privileges, business action or implementations are created. Each listed child retains its own request/result references and authoritative owner boundary. Do not replace the existing source layout.

# Invariants

Every exact direct child in the pinned design tree is present as a verified design companion. Documentary façade aggregation cannot qualify any action, convert missing result into success, or collapse distinct child evidence.

# Integration

```text
Automation Hands documentary child contracts
    ↓
src/actions/sales
    ↓
owner-specific request and result reference readers
```

# Scalability

No semantic limit is imposed on legitimate child record references. Process bounded work with explicit incomplete coverage.

# Determinism

Preserve stable action/child identities and recorded revisions; child ordering does not rewrite prior outcomes.

# Resource safety

Safe Rust only, no raw private data or live operational processing. Read bounded documentary references.

# Errors

A missing child, unresolved owner receipt, conflicting revision or unknown outcome is explicit and cannot imply completion.

# Serialization

No independent wire protocol. Child-specific typed references and statuses remain owned by approved contracts.

# Testing

Proposed EXT141-3676 (NotRun). Fixture: remove the verified direct-child companion coordinate_approved_fulfilment.rs. Expected: documentary coverage check identifies exactly that missing canonical design and façade does not claim complete coverage; other children remain distinct and unchanged.
