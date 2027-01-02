// Money already paid for something the business has not used yet.
//
// A year of insurance paid in one go in January is not January's cost: eleven twelfths of it buys something the business
// will use later. Charging all of it to January makes that month look far worse than it was and every month after it look
// better than it was, and the balance sheet loses an asset the business actually holds.
//
// So the money goes to a prepaid asset, and the cash book records it leaving the account in the same act, because the money
// really did leave. Each month then takes its share out of the asset and into the cost. What is left is what is still to be
// used, which is stated plainly on each one.
//
// The months are split by the engine, exactly, with the odd cent going to the earliest months: a year of 1,000.00 is 83.34
// then 83.33 eleven times, adding back to what was paid. This screen never divides anything.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/accounting/presentation/account_picker_sheet.dart';
import 'package:vimbai_mobile_client/features/accruals/data/accrual_posting.dart';
import 'package:vimbai_mobile_client/features/cashbook/data/cashbook_service.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class PaidUpFrontPage extends StatefulWidget {
  const PaidUpFrontPage({super.key, this.posting, this.ledger, this.cashbook});

  /// A test passes its own services so the page can be exercised without a server.
  final AccrualPostingService? posting;
  final AccountingApiService? ledger;
  final CashBookService? cashbook;

  @override
  State<PaidUpFrontPage> createState() => _PaidUpFrontPageState();
}

class _PaidUpFrontPageState extends State<PaidUpFrontPage> {
  late final AccrualPostingService _posting =
      widget.posting ?? AccrualPostingService.instance;
  late final AccountingApiService _ledger =
      widget.ledger ?? AccountingApiService();
  late final CashBookService _cashbook = widget.cashbook ?? CashBookService();

  final TextEditingController _reference = TextEditingController();
  final TextEditingController _total = TextEditingController();
  final TextEditingController _months = TextEditingController(text: '12');
  final TextEditingController _coversFrom = TextEditingController(
    text: _thisMonth(),
  );
  final TextEditingController _what = TextEditingController();

  List<Account> _costAccounts = const [];
  List<Account> _moneyAccounts = const [];
  List<CashAccount> _held = const [];
  List<Prepayment> _recorded = const [];

  String _expenseAccount = '';
  String _moneyAccount = '';
  String _paidFrom = '';
  bool _reading = true;
  bool _saving = false;
  String? _trouble;
  List<UnregisteredPrepayment> _unregistered = const [];
  String? _unregisteredNext;
  String? _unregisteredError;
  bool _scanning = false;
  bool _unregisteredScanned = false;
  bool _cashOnly = false;

  @override
  void initState() {
    super.initState();
    _read();
  }

  @override
  void dispose() {
    _reference.dispose();
    _total.dispose();
    _months.dispose();
    _coversFrom.dispose();
    _what.dispose();
    super.dispose();
  }

  static String _thisMonth() {
    final today = DateTime.now();
    return '${today.year}-${today.month.toString().padLeft(2, '0')}';
  }

  Future<void> _read() async {
    setState(() {
      _reading = true;
      _trouble = null;
    });
    try {
      final chart = await _ledger.getAllAccounts();
      final recorded = await _posting.prepayments();
      if (!mounted) return;
      setState(() {
        _costAccounts = [
          for (final account in chart)
            if (account.accountType == 'expense') account,
        ]..sort((a, b) => a.accountNumber.compareTo(b.accountNumber));
        _moneyAccounts = [
          for (final account in chart)
            if (account.accountType == 'asset') account,
        ]..sort((a, b) => a.accountNumber.compareTo(b.accountNumber));
        _recorded = recorded;
        _reading = false;
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _reading = false;
        _trouble = CouldNotRead.reasonOf(failure);
      });
    }
    try {
      final accounts = await _cashbook.accounts();
      if (!mounted) return;
      setState(() {
        _held = accounts;
        if (_paidFrom.isEmpty && accounts.length == 1) {
          _paidFrom = accounts.first.code;
        }
      });
    } catch (_) {
      // a Book whose cash accounts could not be read cannot record a payment, which is what the refusal below says
    }
  }

  ExactAmount? get _figure {
    final typed = _total.text.trim();
    if (typed.isEmpty) return null;
    try {
      return ExactAmount.parse(typed);
    } catch (_) {
      return null;
    }
  }

  int get _howManyMonths => int.tryParse(_months.text.trim()) ?? 0;

  /// Everything that would stop the engine posting, said before it is asked.
  String? get _refusal {
    if (_reference.text.trim().isEmpty) {
      return 'Give it a reference of your own, so the same one cannot be recorded twice.';
    }
    final figure = _figure;
    if (figure == null || figure.isZero) {
      return 'Say what was paid.';
    }
    if (_howManyMonths < 1) {
      return 'Say how many months the cover runs for, so each month can take its share.';
    }
    if (!RegExp(r'^\d{4}-\d{2}$').hasMatch(_coversFrom.text.trim())) {
      return 'Say which month the cover starts, as 2026-01.';
    }
    if (_expenseAccount.isEmpty) {
      return 'Say which cost this becomes as it is used up.';
    }
    if (_paidFrom.isEmpty) {
      return 'Say which cash or bank account the money left.';
    }
    if (_moneyAccount.isEmpty) {
      return 'Say which account in the chart the money sits in.';
    }
    return null;
  }

  Future<void> _record() async {
    final refusal = _refusal;
    if (refusal != null) {
      setState(() => _trouble = refusal);
      return;
    }
    setState(() {
      _saving = true;
      _trouble = null;
    });
    try {
      await _posting.recordPrepayment(
        reference: _reference.text,
        total: _figure!,
        months: _howManyMonths,
        coversFrom: _coversFrom.text,
        paidFrom: _paidFrom,
        moneyAccount: _moneyAccount,
        expenseAccount: _expenseAccount,
        description: _what.text,
      );
      if (!mounted) return;
      _reference.clear();
      _total.clear();
      _what.clear();
      setState(() => _saving = false);
      await _read();
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _trouble = CouldNotRead.reasonOf(failure);
      });
    }
  }

  Future<void> _useUp(Prepayment prepayment) async {
    final month = prepayment.nextMonth;
    if (month.isEmpty) return;
    setState(() {
      _saving = true;
      _trouble = null;
    });
    try {
      await _posting.releaseMonth(prepaymentId: prepayment.id, period: month);
      if (!mounted) return;
      setState(() => _saving = false);
      await _read();
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _trouble = CouldNotRead.reasonOf(failure);
      });
    }
  }

  void _selectUnregisteredSource(bool cashOnly) {
    if (_cashOnly == cashOnly) return;
    setState(() {
      _cashOnly = cashOnly;
      _unregistered = const [];
      _unregisteredNext = null;
      _unregisteredError = null;
      _unregisteredScanned = false;
    });
  }

  Future<void> _scanUnregistered() async {
    setState(() {
      _scanning = true;
      _unregisteredError = null;
    });
    try {
      final page = await _posting.unregisteredPrepayments(
        cursor: _unregisteredNext,
        cashOnly: _cashOnly,
      );
      if (!mounted) return;
      setState(() {
        _unregisteredScanned = true;
        _unregistered = [..._unregistered, ...page.items];
        _unregisteredNext = page.next;
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() => _unregisteredError = CouldNotRead.reasonOf(failure));
    } finally {
      if (mounted) setState(() => _scanning = false);
    }
  }

  Future<void> _openRegisterPreview(UnregisteredPrepayment finding) async {
    final restored = await showDialog<bool>(
      context: context,
      builder: (_) => _RegisterPreviewDialog(
        posting: _posting,
        finding: finding,
        expenseAccounts: _costAccounts,
      ),
    );
    if (!mounted || restored != true) return;
    setState(() {
      _unregistered = const [];
      _unregisteredNext = null;
      _unregisteredScanned = false;
    });
    await _read();
  }

  String _costName(String number) {
    for (final account in _costAccounts) {
      if (account.accountNumber == number) return account.accountName;
    }
    return number;
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Paid up front'))),
      body: _reading
          ? const Center(child: CircularProgressIndicator())
          : ListView(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 32),
              children: [
                Text(
                  context.say(
                    'Money already paid for something used over several months is not one month\'s cost. It is kept as something the business still has, and each month takes its share out of it.',
                  ),
                  style: theme.textTheme.bodyMedium,
                ),
                const SizedBox(height: 16),
                TextField(
                  controller: _reference,
                  decoration: InputDecoration(
                    labelText: context.say('Your reference'),
                    helperText: context.say(
                      'The policy number, or whatever you would call it.',
                    ),
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _total,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: InputDecoration(
                    labelText: context.say('What was paid'),
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _months,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(
                    labelText: context.say('How many months it covers'),
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _coversFrom,
                  decoration: InputDecoration(
                    labelText: context.say('The month the cover starts'),
                    helperText: context.say(
                      'As 2026-01. Its own month is the first share.',
                    ),
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                InkWell(
                  onTap: () async {
                    final picked = await showAccountPicker(
                      context,
                      accounts: _costAccounts,
                    );
                    if (picked == null || !mounted) return;
                    setState(() => _expenseAccount = picked.accountNumber);
                  },
                  child: InputDecorator(
                    decoration: InputDecoration(
                      labelText: context.say('What it becomes as it is used'),
                      helperText: context.say(
                        'The cost each month takes its share into.',
                      ),
                      border: OutlineInputBorder(),
                    ),
                    child: Text(
                      _expenseAccount.isEmpty
                          ? context.say('Choose the cost')
                          : '$_expenseAccount · ${_costName(_expenseAccount)}',
                    ),
                  ),
                ),
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: _paidFrom.isEmpty ? null : _paidFrom,
                  decoration: InputDecoration(
                    labelText: context.say('Paid from'),
                    border: OutlineInputBorder(),
                  ),
                  items: [
                    for (final account in _held)
                      DropdownMenuItem(
                        value: account.code,
                        child: Text(
                          context.sayWith('Paid from {name}', {
                            'name': '${account.name}',
                          }),
                        ),
                      ),
                  ],
                  onChanged: _saving
                      ? null
                      : (value) => setState(() => _paidFrom = value ?? ''),
                ),
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: _moneyAccount.isEmpty ? null : _moneyAccount,
                  decoration: InputDecoration(
                    labelText: context.say('The account the money sits in'),
                    helperText: context.say(
                      'The ledger credits this one; the cash book moves the other.',
                    ),
                    border: OutlineInputBorder(),
                  ),
                  items: [
                    for (final account in _moneyAccounts)
                      DropdownMenuItem(
                        value: account.accountNumber,
                        child: Text(
                          '${account.accountNumber} · ${account.accountName}',
                        ),
                      ),
                  ],
                  onChanged: _saving
                      ? null
                      : (value) => setState(() => _moneyAccount = value ?? ''),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _what,
                  decoration: InputDecoration(
                    labelText: context.say('What it was for'),
                    helperText: context.say(
                      'Optional: insurance, rent in advance, a licence.',
                    ),
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 20),
                FilledButton(
                  onPressed: _saving ? null : _record,
                  child: Text(
                    _saving
                        ? context.say('Recording...')
                        : context.say('Record what was paid'),
                  ),
                ),
                if (_trouble != null) ...[
                  const SizedBox(height: 16),
                  Text(
                    _trouble!,
                    style: theme.textTheme.bodyMedium?.copyWith(
                      color: theme.colorScheme.error,
                    ),
                  ),
                ],
                const SizedBox(height: 28),
                ExpansionTile(
                  title: Text(context.say('Unregistered prepayments')),
                  children: [
                    Wrap(
                      spacing: 8,
                      children: [
                        ChoiceChip(
                          label: Text(context.say('Journal entries')),
                          selected: !_cashOnly,
                          onSelected: _scanning
                              ? null
                              : (_) => _selectUnregisteredSource(false),
                        ),
                        ChoiceChip(
                          label: Text(context.say('Cash entries')),
                          selected: _cashOnly,
                          onSelected: _scanning
                              ? null
                              : (_) => _selectUnregisteredSource(true),
                        ),
                      ],
                    ),
                    if (_unregisteredError != null) Text(_unregisteredError!),
                    for (final finding in _unregistered)
                      ListTile(
                        title: Text(finding.reference),
                        subtitle: Column(
                          mainAxisSize: MainAxisSize.min,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(switch (finding.reason) {
                              'missing_register' => 'Register row missing',
                              'missing_cash_entry' =>
                                'Register and matching cash entry missing',
                              'ambiguous_cash_entries' =>
                                'Multiple cash entries need review',
                              'cash_without_journal' =>
                                'Cash entry without a matching journal or register row',
                              _ => 'Journal evidence needs review',
                            }),
                            Text(
                              [
                                finding.date,
                                finding.amount,
                              ].where((text) => text.isNotEmpty).join(' · '),
                            ),
                            if (finding.journalId.isNotEmpty)
                              SelectableText(
                                context.sayWith('Journal {journalid}', {
                                  'journalid': '${finding.journalId}',
                                }),
                              ),
                            if (finding.cashEntryId.isNotEmpty)
                              SelectableText(
                                context.sayWith('Cash entry {cashentryid}', {
                                  'cashentryid': '${finding.cashEntryId}',
                                }),
                              ),
                            if (finding.cashCandidateId.isNotEmpty)
                              SelectableText(
                                context.sayWith(
                                  'Possible cash entry {cashcandidateid}',
                                  {
                                    'cashcandidateid':
                                        '${finding.cashCandidateId}',
                                  },
                                ),
                              ),
                            if (finding.reason == 'missing_register' &&
                                finding.journalId.isNotEmpty)
                              TextButton(
                                onPressed: () => _openRegisterPreview(finding),
                                child: Text(context.say('Preview register')),
                              ),
                          ],
                        ),
                      ),
                    if (_unregisteredScanned &&
                        _unregistered.isEmpty &&
                        _unregisteredNext == null)
                      ListTile(
                        title: Text(
                          _cashOnly
                              ? context.say(
                                  'No cash-only prepayment candidates found.',
                                )
                              : context.say(
                                  'No unregistered prepayment journals found.',
                                ),
                        ),
                      ),
                    if (!_unregisteredScanned || _unregisteredNext != null)
                      TextButton(
                        onPressed: _scanning ? null : _scanUnregistered,
                        child: Text(
                          _scanning
                              ? (_cashOnly
                                    ? context.say('Scanning cash book')
                                    : context.say('Scanning journal'))
                              : _unregisteredScanned
                              ? context.say('Scan next page')
                              : (_cashOnly
                                    ? context.say('Scan cash book')
                                    : context.say('Scan journal')),
                        ),
                      ),
                  ],
                ),
                Text(
                  context.say('Still to be used'),
                  style: theme.textTheme.titleSmall,
                ),
                const SizedBox(height: 6),
                if (_recorded.isEmpty)
                  Text(
                    context.say(
                      'Nothing has been paid up front yet. Anything recorded here appears until its months are used up.',
                    ),
                    style: theme.textTheme.bodySmall,
                  ),
                for (final prepayment in _recorded)
                  Card(
                    child: Padding(
                      padding: const EdgeInsets.all(12),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            prepayment.description.trim().isEmpty
                                ? prepayment.reference
                                : '${prepayment.reference} · ${prepayment.description}',
                            style: theme.textTheme.titleSmall,
                          ),
                          const SizedBox(height: 4),
                          Text(
                            context.sayWith(
                              '{stilltouse} still to be used of {total} paid, over {months} months from {coversfrom}.',
                              {
                                'stilltouse': '${prepayment.stillToUse}',
                                'total': '${prepayment.total}',
                                'months': '${prepayment.months}',
                                'coversfrom': '${prepayment.coversFrom}',
                              },
                            ),
                            style: theme.textTheme.bodySmall,
                          ),
                          const SizedBox(height: 8),
                          if (prepayment.creationNeedsReview)
                            Text(
                              context.say(
                                'Review the original journal and cash entry before releasing another month.',
                              ),
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: theme.colorScheme.error,
                              ),
                            ),
                          if (prepayment.hasReleaseReview)
                            Text(
                              context.say(
                                'Some months need journal review before they can be confirmed.',
                              ),
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: theme.colorScheme.error,
                              ),
                            ),
                          if (prepayment.releaseReceipts.isNotEmpty)
                            ExpansionTile(
                              tilePadding: EdgeInsets.zero,
                              title: Text(
                                context.say('Monthly release history'),
                              ),
                              children: [
                                for (final receipt
                                    in prepayment.releaseReceipts)
                                  _ReleaseEvidence(receipt: receipt),
                              ],
                            ),
                          if (!prepayment.creationNeedsReview &&
                              prepayment.isUsedUp &&
                              !prepayment.hasReleaseReview)
                            Text(
                              context.say(
                                'Every month of it has been used up.',
                              ),
                              style: theme.textTheme.bodySmall,
                            ),
                          if (!prepayment.creationNeedsReview &&
                              !prepayment.isUsedUp)
                            Align(
                              alignment: Alignment.centerRight,
                              child: TextButton(
                                onPressed: _saving
                                    ? null
                                    : () => _useUp(prepayment),
                                child: Text(
                                  context.sayWith(
                                    'Use up {nextmonth} · {nextamount}',
                                    {
                                      'nextmonth': '${prepayment.nextMonth}',
                                      'nextamount': '${prepayment.nextAmount}',
                                    },
                                  ),
                                ),
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
              ],
            ),
    );
  }
}

class _ReleaseEvidence extends StatelessWidget {
  const _ReleaseEvidence({required this.receipt});

  final PrepaymentRelease receipt;

  @override
  Widget build(BuildContext context) {
    final label = switch (receipt.verification) {
      ReleaseVerification.verified => context.say('Verified'),
      ReleaseVerification.verifiedLegacy => context.say(
        'Verified from journal history',
      ),
      ReleaseVerification.needsReview => context.say('Needs journal review'),
    };
    if (receipt.verification == ReleaseVerification.needsReview) {
      return ListTile(title: Text(receipt.period), subtitle: Text(label));
    }
    return ListTile(
      title: Text(receipt.period),
      subtitle: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('$label · ${receipt.amount} · ${receipt.entryDate}'),
          SelectableText(
            context.sayWith('Journal {journalentryid}', {
              'journalentryid': '${receipt.journalEntryId}',
            }),
          ),
        ],
      ),
    );
  }
}

class _RegisterPreviewDialog extends StatefulWidget {
  const _RegisterPreviewDialog({
    required this.posting,
    required this.finding,
    required this.expenseAccounts,
  });

  final AccrualPostingService posting;
  final UnregisteredPrepayment finding;
  final List<Account> expenseAccounts;

  @override
  State<_RegisterPreviewDialog> createState() => _RegisterPreviewDialogState();
}

class _RegisterPreviewDialogState extends State<_RegisterPreviewDialog> {
  late String _coversFrom = widget.finding.date.split('-').take(2).join('-');
  String _months = '';
  String? _expenseAccount;
  bool _loading = false;
  String? _issue;
  PrepaymentRegisterPreview? _draft;

  Future<void> _preview() async {
    final months = int.tryParse(_months.trim());
    final expense = _expenseAccount;
    if (months == null || months < 1 || expense == null) {
      setState(
        () => _issue =
            'Enter the original months of cover and select the expense account.',
      );
      return;
    }
    setState(() {
      _loading = true;
      _issue = null;
      _draft = null;
    });
    try {
      final draft = await widget.posting.previewPrepaymentRegister(
        journalId: widget.finding.journalId,
        coversFrom: _coversFrom.trim(),
        months: months,
        expenseAccount: expense,
      );
      if (mounted) setState(() => _draft = draft);
    } catch (failure) {
      if (mounted) setState(() => _issue = CouldNotRead.reasonOf(failure));
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _restore() async {
    final draft = _draft;
    final months = int.tryParse(_months.trim());
    final expense = _expenseAccount;
    if (draft == null || !draft.canRestore || months == null || expense == null)
      return;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: Text(context.say('Restore this register?')),
        content: Text(
          context.say(
            'Confirm the schedule against the original payment documents. Vimbai will add the register row using the existing journal and cash entry.',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(dialogContext).pop(false),
            child: Text(context.say('Cancel')),
          ),
          FilledButton(
            onPressed: () => Navigator.of(dialogContext).pop(true),
            child: Text(context.say('Confirm restoration')),
          ),
        ],
      ),
    );
    if (!mounted || confirmed != true) return;
    setState(() {
      _loading = true;
      _issue = null;
    });
    try {
      await widget.posting.restorePrepaymentRegister(
        journalId: widget.finding.journalId,
        coversFrom: _coversFrom.trim(),
        months: months,
        expenseAccount: expense,
        restoreToken: draft.restoreToken,
      );
      if (mounted) Navigator.of(context).pop(true);
    } catch (failure) {
      if (mounted) setState(() => _issue = CouldNotRead.reasonOf(failure));
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final draft = _draft;
    return AlertDialog(
      title: Text(
        context.sayWith('Preview register · {reference}', {
          'reference': '${widget.finding.reference}',
        }),
      ),
      scrollable: true,
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            context.say(
              'Use the original payment documents to confirm the schedule.',
            ),
          ),
          TextFormField(
            initialValue: _coversFrom,
            enabled: !_loading,
            decoration: InputDecoration(
              labelText: context.say('Original start month'),
            ),
            onChanged: (value) => setState(() {
              _coversFrom = value;
              _draft = null;
            }),
          ),
          TextFormField(
            enabled: !_loading,
            keyboardType: TextInputType.number,
            decoration: InputDecoration(
              labelText: context.say('Original months of cover'),
            ),
            onChanged: (value) => setState(() {
              _months = value;
              _draft = null;
            }),
          ),
          DropdownButtonFormField<String>(
            initialValue: _expenseAccount,
            decoration: InputDecoration(
              labelText: context.say('Original expense account'),
            ),
            items: [
              for (final account in widget.expenseAccounts)
                DropdownMenuItem(
                  value: account.accountNumber,
                  child: Text(account.accountName),
                ),
            ],
            onChanged: _loading
                ? null
                : (value) => setState(() {
                    _expenseAccount = value;
                    _draft = null;
                  }),
          ),
          if (_issue != null) Text(_issue!),
          if (draft != null) ...[
            Text(
              context.sayWith('Draft total · {total}', {
                'total': '${draft.total}',
              }),
            ),
            for (final month in draft.schedule)
              Text(
                '${month.period} · ${month.amount}${month.hasReleaseJournal ? ' · Review existing release journal' : ''}',
              ),
          ],
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(context.say('Close')),
        ),
        FilledButton(
          onPressed: _loading ? null : _preview,
          child: Text(
            _loading
                ? context.say('Checking evidence')
                : context.say('Check evidence'),
          ),
        ),
        if (draft?.canRestore == true)
          FilledButton(
            onPressed: _loading ? null : _restore,
            child: Text(context.say('Restore register')),
          ),
      ],
    );
  }
}
