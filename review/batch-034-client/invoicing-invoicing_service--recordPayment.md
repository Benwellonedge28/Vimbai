# recordPayment: Flutter client acceptance contract

**Workstream:** invoicing. **Status:** Proposed / NotRun.  
**Pinned declaration:** [recordPayment](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/invoicing_service.dart#L825) at Git blob `428df54fd9a41fcfdc1a711d7091b68831454801`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_base/invoices/${Uri.encodeComponent(invoice.invoiceNumber)}/record-payment`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Keep exact issued history, scoped customer identity and approved original invoice amounts. Creation, artifact issuance, recognition and external settlement are independently verified. Record or read original externally observed payment evidence without initiating transfer. Ledger recognition and invoice lifecycle are separately evidenced.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [invoice_posts_the_sale_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/invoice_posts_the_sale_test.dart#L7). It is context, not evidence of execution or exact coverage of this method.
