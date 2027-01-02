// One invoice: what was billed, what has come in, and recording the next payment.
//
// Recording a payment against an invoice is not the same as posting it: the engine writes no journal entry, and says so in
// its own answer. That distinction is kept on the screen rather than smoothed over, because a Book whose invoices are all
// marked paid and whose income statement has never seen the money is exactly the mistake a business finds out about at
// year end.
import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/accounting/models/journal_entry_drafting.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/cashbook/data/cashbook_service.dart';
import 'package:vimbai_mobile_client/features/invoicing/data/invoicing_service.dart';
import 'package:vimbai_mobile_client/features/invoicing/data/sale_posting.dart';
import 'package:vimbai_mobile_client/features/invoicing/data/sales_return.dart';
import 'package:vimbai_mobile_client/features/invoicing/presentation/take_a_sale_back_sheet.dart';
import 'package:vimbai_mobile_client/features/tax/data/sale_tax.dart';
import 'package:vimbai_mobile_client/features/tax/data/tax_table.dart';
import 'package:vimbai_mobile_client/features/invoicing/presentation/take_payment_in_sheet.dart';
import 'package:vimbai_mobile_client/core/widgets/whole_amount.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class InvoiceDetailPage extends StatefulWidget {
  const InvoiceDetailPage({
    super.key,
    required this.invoice,
    this.service,
    this.accounting,
    this.cash,
    this.tax,
    this.returns,
    this.sales,
  });

  final Invoice invoice;

  /// A test passes its own service so the page can be exercised without a server.
  final InvoicingService? service;

  /// The ledger this Book posts to, injectable for the same reason.
  final AccountingApiService? accounting;

  /// The cash book, for taking in the money a payment is about.
  final CashBookService? cash;

  /// The Book's taxes, injectable so a test can answer without a server.
  final SaleTaxReads? tax;

  /// The returns route, injectable for the same reason.
  final SalesReturnService? returns;

  /// The sales journal, which posts a sale billed in another money, injectable for the same reason.
  final SalePostingService? sales;

  @override
  State<InvoiceDetailPage> createState() => _InvoiceDetailPageState();
}

class _InvoiceDetailPageState extends State<InvoiceDetailPage> {
  late final InvoicingService _invoices =
      widget.service ?? InvoicingService.instance;

  late final AccountingApiService _ledger =
      widget.accounting ?? AccountingApiService();

  late final CashBookService _cash = widget.cash ?? CashBookService();

  late final SaleTaxReads _tax = widget.tax ?? EngineSaleTax();

  late final SalePostingService _sales =
      widget.sales ?? SalePostingService.instance;

  late Invoice _invoice = widget.invoice;
  bool _recording = false;
  bool _posting = false;
  bool _posted = false;

  /// The payment just recorded, while it has not yet reached the cash book.
  ExactAmount? _toTakeIn;
  bool _taking = false;

  Future<void> _recordPayment() async {
    final amount = await showDialog<ExactAmount>(
      context: context,
      builder: (ctx) => _PaymentDialog(outstanding: _invoice.outstanding),
    );
    if (amount == null || !mounted) return;
    setState(() => _recording = true);
    try {
      final result = await _invoices.recordPayment(_invoice, amount);
      if (!mounted) return;
      setState(() {
        _recording = false;
        _toTakeIn = amount;
        _invoice = Invoice(
          invoiceNumber: _invoice.invoiceNumber,
          customerId: _invoice.customerId,
          invoiceDate: _invoice.invoiceDate,
          dueDate: _invoice.dueDate,
          total: _invoice.total,
          discount: _invoice.discount,
          amountDue: _invoice.due,
          paid: result.paid,
          status: result.status,
          lines: _invoice.lines,
        );
      });
      _say(
        result.settled
            ? context.sayWith(
                '{invoicenumber} is settled. The sale itself posts in Journal entries.',
                {'invoicenumber': _invoice.invoiceNumber},
              )
            : context.sayWith(
                '{amount} recorded. {outstanding} still to come in.',
                {
                  'amount': result.amount.toDecimalString(),
                  'outstanding': result.outstanding.toDecimalString(),
                },
              ),
      );
    } catch (failure) {
      if (!mounted) return;
      setState(() => _recording = false);
      _say(CouldNotRead.reasonOf(failure));
    }
  }

  /// Record the money the payment was made with.
  ///
  /// The payment lowered what is owed; the money still has to land somewhere. Nothing here guesses which account it reached,
  /// and nothing is recorded twice: the failing case is a Book whose invoices are all settled and whose cash book has never
  /// seen a penny.
  Future<void> _takeTheMoneyIn() async {
    final amount = _toTakeIn;
    if (amount == null) return;
    setState(() => _taking = true);
    final entry = await TakePaymentInSheet.show(
      context,
      amount: amount,
      invoiceNumber: _invoice.invoiceNumber,
      customer: _invoice.customerId,
      cash: _cash,
      ledger: _ledger,
    );
    if (!mounted) return;
    setState(() {
      _taking = false;
      if (entry != null) _toTakeIn = null;
    });
    if (entry != null) {
      _say(
        context.sayWith(
          '{value} is in {description}. Its ledger entry is one tap on that receipt.',
          {
            'value': (entry.amount.toDecimalString()).toString(),
            'description': '${entry.description}',
          },
        ),
      );
    }
  }

  /// Put the sale itself into the ledger.
  ///
  /// Recording a payment against an invoice is bookkeeping against the invoice; the money reaching the books is a journal
  /// entry, and the ledger has exactly one route into it. This walks that route with the person rather than instead of
  /// them: the two accounts are proposed from their own chart, shown as they will be posted, and nothing is written until
  /// they say so. The invoice number travels as the entry's reference, so trying twice cannot post the same sale twice -
  /// the engine refuses the second one by name.
  Future<void> _postTheSale() async {
    setState(() => _posting = true);
    try {
      final accounts = await _ledger.getAllAccounts();
      final owed = _account(
        accounts,
        (account) =>
            account.accountType == 'asset' &&
            (account.accountName.toLowerCase().contains('receivable') ||
                account.accountName.toLowerCase().contains('debtor')),
      );
      final earned = _account(
        accounts,
        (account) =>
            account.accountType == 'revenue' ||
            account.accountType == 'income' ||
            account.accountName.toLowerCase().contains('sales'),
      );
      if (owed == null || earned == null) {
        throw Exception(
          owed == null
              ? context.say(
                  'This Book\'s chart has no Accounts Receivable account, so the sale cannot be posted from here. Add one in Chart of accounts.',
                )
              : context.say(
                  'This Book\'s chart has no Sales account, so the sale cannot be posted from here. Add one in Chart of accounts.',
                ),
        );
      }
      // the sale carries what the customer actually owes: a discount given before the invoice was raised is not revenue
      // and, just as importantly, is not taxed, because they never paid it
      final total = _invoice.due;
      // the taxes this Book charges on a sale on the invoice's own day. Which taxes hold, and at what rate, is the
      // Book's business, so the phone asks rather than assuming: a rate is a fact about somebody's registration.
      List<BookTax> onSales = const [];
      String? taxTrouble;
      try {
        onSales = await _tax.chargedOnSales(_invoice.invoiceDate);
      } catch (failure) {
        taxTrouble = CouldNotRead.reasonOf(failure);
      }
      // what the engine says the chosen taxes come to on this invoice, kept out of the builder so the answer survives a
      // rebuild of the dialog
      TaxPreview? carried;
      var chosen = <String>[];
      final confirmed = await showDialog<bool>(
        context: context,
        builder: (ctx) => StatefulBuilder(
          builder: (ctx, setDialogState) {
            Future<void> ask(String name) async {
              setDialogState(() {
                chosen = chosen.contains(name)
                    ? (chosen.toList()..remove(name))
                    : [...chosen, name];
              });
              try {
                final answer = await _tax.preview(
                  date: _invoice.invoiceDate,
                  gross: _invoice.total.toDecimalString(),
                  taxes: chosen,
                  discount: _invoice.discount.toDecimalString(),
                );
                setDialogState(() => carried = answer);
              } catch (failure) {
                setDialogState(() => carried = null);
              }
            }

            return AlertDialog(
              title: Text(context.say('Post the sale')),
              content: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    context
                        .sayWith('Dr {accountnumber} {accountname}  {value}', {
                          'accountnumber': '${owed.accountNumber}',
                          'accountname': '${owed.accountName}',
                          'value': (total.toDecimalString()).toString(),
                        }),
                  ),
                  Text(
                    context
                        .sayWith('Cr {accountnumber} {accountname}  {value}', {
                          'accountnumber': '${earned.accountNumber}',
                          'accountname': '${earned.accountName}',
                          'value': ((carried?.net ?? total).toDecimalString())
                              .toString(),
                        }),
                  ),
                  const SizedBox(height: 12),
                  Text(
                    context.sayWith(
                      '{value} is what the customer pays. Any tax is taken out of it and each tax goes to its own account.',
                      {'value': (total.toDecimalString()).toString()},
                    ),
                    style: Theme.of(ctx).textTheme.bodySmall,
                  ),
                  if (taxTrouble != null) ...[
                    const SizedBox(height: 8),
                    Text(
                      context.sayWith(
                        'The taxes this Book charges could not be read, so this sale will be posted without tax. {taxtrouble}',
                        {'taxtrouble': '${taxTrouble}'},
                      ),
                      style: Theme.of(ctx).textTheme.bodySmall,
                    ),
                  ],
                  if (onSales.isNotEmpty) ...[
                    const SizedBox(height: 8),
                    Wrap(
                      spacing: 8,
                      children: [
                        for (final tax in onSales)
                          FilterChip(
                            label: Text('${tax.name} ${tax.rateText}'),
                            selected: chosen.contains(tax.name),
                            onSelected: (_) => ask(tax.name),
                          ),
                      ],
                    ),
                    if (carried != null && !carried!.carriesNothing) ...[
                      const SizedBox(height: 8),
                      Text(
                        carried!.reading,
                        style: Theme.of(ctx).textTheme.bodySmall,
                      ),
                    ],
                  ],
                  const SizedBox(height: 12),
                  Text(
                    context.sayWith(
                      'Reference {invoicenumber}. Posted entries are corrected by reversing them, never edited.',
                      {'invoicenumber': '${_invoice.invoiceNumber}'},
                    ),
                    style: Theme.of(ctx).textTheme.bodySmall,
                  ),
                ],
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.of(ctx).pop(false),
                  child: Text(context.say('Not now')),
                ),
                ElevatedButton(
                  onPressed: () => Navigator.of(ctx).pop(true),
                  child: Text(context.say('Post it')),
                ),
              ],
            );
          },
        ),
      );
      if (confirmed != true || !mounted) {
        setState(() => _posting = false);
        return;
      }
      // A sale billed in another money is carried into the Book's own money by the engine, at the rate the invoice was
      // raised at, so it is posted through the sales journal rather than built here from the figures the customer sees.
      // Building the lines here would carry 100,000 dollars as if they were 100,000 of the Book's money.
      if (_invoice.billedAbroad) {
        try {
          final posted = await _sales.post(
            entryDate: _invoice.invoiceDate,
            invoiceNumber: _invoice.invoiceNumber,
            customerId: _invoice.customerId,
            total: _invoice.total,
            discount: _invoice.discount.isZero ? null : _invoice.discount,
            taxes: chosen,
            currency: _invoice.currency,
            rate: _invoice.rate,
          );
          if (!mounted) return;
          setState(() {
            _posting = false;
            _posted = true;
          });
          _say(
            context.sayWith(
              '{invoicenumber} is in the ledger, carried at {totalamount} in this Book\'s money.',
              {
                'invoicenumber': '${_invoice.invoiceNumber}',
                'totalamount': '${posted.totalAmount}',
              },
            ),
          );
        } catch (failure) {
          if (!mounted) return;
          setState(() => _posting = false);
          _say(CouldNotRead.reasonOf(failure));
        }
        return;
      }
      final lines = carried != null
          ? saleLinesFor(
              preview: carried!,
              owed: PostingAccount(
                accountNumber: owed.accountNumber,
                accountName: owed.accountName,
              ),
              earned: PostingAccount(
                accountNumber: earned.accountNumber,
                accountName: earned.accountName,
              ),
              reference: _invoice.invoiceNumber,
            )
          : untaxedSaleLines(
              owed: PostingAccount(
                accountNumber: owed.accountNumber,
                accountName: owed.accountName,
              ),
              earned: PostingAccount(
                accountNumber: earned.accountNumber,
                accountName: earned.accountName,
              ),
              total: total,
              reference: _invoice.invoiceNumber,
            );
      await _ledger.createJournalEntry(
        buildJournalEntry(
          id: const Uuid().v4(),
          entryDate: DateTime.parse(_invoice.invoiceDate),
          description: 'Invoice ${_invoice.invoiceNumber}',
          referenceNumber: _invoice.invoiceNumber,
          lines: lines,
        ),
      );
      if (!mounted) return;
      setState(() {
        _posting = false;
        _posted = true;
      });
      _say(
        context.sayWith('{invoicenumber} is in the ledger.', {
          'invoicenumber': '${_invoice.invoiceNumber}',
        }),
      );
    } catch (failure) {
      if (!mounted) return;
      setState(() => _posting = false);
      _say(CouldNotRead.reasonOf(failure));
    }
  }

  /// The first account in the chart that answers to [wanted].
  Account? _account(List<Account> accounts, bool Function(Account) wanted) {
    for (final account in accounts) {
      if (wanted(account)) return account;
    }
    return null;
  }

  void _say(String words) => ScaffoldMessenger.of(
    context,
  ).showSnackBar(SnackBar(content: Text(words)));

  @override
  Widget build(BuildContext context) {
    final owing = _invoice.outstanding;
    return Scaffold(
      appBar: AppBar(title: Text(_invoice.invoiceNumber)),
      floatingActionButton: owing.isZero
          ? null
          : FloatingActionButton.extended(
              onPressed: _recording ? null : _recordPayment,
              icon: const Icon(Icons.payments_outlined),
              label: Text(context.say('Record a payment')),
            ),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Text(
            _invoice.status == 'paid'
                ? context.say('Settled')
                : context.sayWith('{value} still to come in', {
                    'value': owing.toDecimalString(),
                  }),
            style: Theme.of(context).textTheme.titleLarge,
          ),
          const SizedBox(height: 4),
          Text(
            context.sayWith('Raised {invoicedate} · due {duedate}', {
              'invoicedate': '${_invoice.invoiceDate}',
              'duedate': '${_invoice.dueDate}',
            }),
          ),
          const SizedBox(height: 16),
          _row(
            context.say('Total'),
            _invoice.total.toDecimalString(),
            bold: true,
          ),
          if (_invoice.billedAbroad)
            _row(context.say('Money'), _invoice.currency),
          if (_invoice.moneyWord.isNotEmpty)
            Text(
              _invoice.moneyWord,
              style: Theme.of(context).textTheme.bodySmall,
            ),
          if (!_invoice.discount.isZero)
            _row(
              context.say('Less discount'),
              '-${_invoice.discount.toDecimalString()}',
            ),
          if (!_invoice.discount.isZero)
            _row(
              context.say('Owed'),
              _invoice.due.toDecimalString(),
              bold: true,
            ),
          _row(context.say('Paid'), _invoice.paid.toDecimalString()),
          _row(context.say('Still owing'), owing.toDecimalString(), bold: true),
          const Divider(height: 32),
          Text(
            context.say('Lines'),
            style: TextStyle(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 8),
          for (final line in _invoice.lines)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 4),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      context.sayWith('{description} · {value} at {valuex}', {
                        'description': '${line.description}',
                        'value': (line.quantity.toDecimalString()).toString(),
                        'valuex': (line.unitPrice.toDecimalString()).toString(),
                      }),
                    ),
                  ),
                  WholeAmount(child: Text(line.amount.toDecimalString())),
                ],
              ),
            ),
          const Divider(height: 32),
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: const Icon(Icons.menu_book_outlined),
            title: Text(context.say('Post the sale to the ledger')),
            subtitle: Text(
              _posted
                  ? context.sayWith(
                      'This sale is in the ledger under reference {invoicenumber}.',
                      {'invoicenumber': _invoice.invoiceNumber},
                    )
                  : context.sayWith(
                      'Dr Accounts Receivable, Cr Sales, for {value}. You will see the entry before it is posted.',
                      {'value': _invoice.due.toDecimalString()},
                    ),
            ),
            trailing: _posted
                ? const Icon(Icons.check_circle_outline)
                : const Icon(Icons.chevron_right),
            enabled: !_posted && !_posting,
            onTap: _postTheSale,
          ),
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: const Icon(Icons.undo),
            title: Text(context.say('Take this sale back')),
            subtitle: Text(
              context.sayWith(
                'Goods come back: the customer is credited {value} in full, and the tax the sale carried leaves its own expense and what you owe.',
                {'value': (_invoice.due.toDecimalString()).toString()},
              ),
            ),
            trailing: const Icon(Icons.chevron_right),
            onTap: () async {
              final posted = await showTakeASaleBack(
                context,
                invoice: _invoice,
                tax: _tax,
                returns: widget.returns,
              );
              if (posted == true && mounted) setState(() {});
            },
          ),
          const SizedBox(height: 8),
          Text(
            context.say(
              'Recording a payment here is bookkeeping against the invoice. The money reaching the ledger is a journal entry, and this screen writes one through the same route as Accounting does.',
            ),
            style: Theme.of(context).textTheme.bodySmall,
          ),
          if (_toTakeIn != null) ...[
            const SizedBox(height: 8),
            Card(
              color: Theme.of(context).colorScheme.surfaceContainerHighest,
              child: ListTile(
                leading: const Icon(Icons.savings_outlined),
                title: Text(
                  context.sayWith('{value} is not in the cash book yet', {
                    'value': (_toTakeIn!.toDecimalString()).toString(),
                  }),
                ),
                subtitle: Text(
                  context.say(
                    'The invoice knows it was paid. Record where the money went so the cash book knows it too.',
                  ),
                ),
                trailing: _taking
                    ? const SizedBox(
                        width: 18,
                        height: 18,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : const Icon(Icons.chevron_right),
                onTap: _taking ? null : _takeTheMoneyIn,
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _row(String label, String value, {bool bold = false}) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 2),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(
          label,
          style: TextStyle(fontWeight: bold ? FontWeight.bold : null),
        ),
        WholeAmount(
          child: Text(
            value,
            style: TextStyle(fontWeight: bold ? FontWeight.bold : null),
          ),
        ),
      ],
    ),
  );
}

/// Asks for a payment, starting from what is still owing.
class _PaymentDialog extends StatefulWidget {
  const _PaymentDialog({required this.outstanding});

  final ExactAmount outstanding;

  @override
  State<_PaymentDialog> createState() => _PaymentDialogState();
}

class _PaymentDialogState extends State<_PaymentDialog> {
  late final TextEditingController _amount = TextEditingController(
    text: widget.outstanding.toDecimalString(),
  );
  String? _complaint;

  @override
  void dispose() {
    _amount.dispose();
    super.dispose();
  }

  void _give() {
    final typed = ExactAmount.tryParse(_amount.text.trim());
    if (typed == null) {
      setState(() => _complaint = context.say('That is not a figure.'));
      return;
    }
    if (typed.isZero) {
      setState(
        () =>
            _complaint = context.say('A payment has to be more than nothing.'),
      );
      return;
    }
    if (typed > widget.outstanding) {
      setState(
        () => _complaint = context.sayWith(
          'That is more than the {value} still owing.',
          {'value': widget.outstanding.toDecimalString()},
        ),
      );
      return;
    }
    Navigator.of(context).pop(typed);
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(context.say('Record a payment')),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          TextField(
            controller: _amount,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: InputDecoration(
              labelText: context.say('Amount received'),
              helperText: context.sayWith(
                '{value} is still owing on this invoice',
                {'value': (widget.outstanding.toDecimalString()).toString()},
              ),
            ),
          ),
          if (_complaint != null) ...[
            const SizedBox(height: 8),
            Text(
              _complaint!,
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
          ],
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(context.say('Not now')),
        ),
        ElevatedButton(onPressed: _give, child: Text(context.say('Record it'))),
      ],
    );
  }
}
