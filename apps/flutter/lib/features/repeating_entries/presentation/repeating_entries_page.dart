// What comes back by itself.
//
// A person writes the rent down once. The page shows when each entry comes next, and what is due and not yet in the books. Before
// anything is stopped or posted for days that are past, the page says so.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:vimbai_mobile_client/features/accounting/presentation/account_picker_sheet.dart';
import 'package:vimbai_mobile_client/features/repeating_entries/data/repeating_entries.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/features/working_days/data/working_days.dart'
    show WorkingDaysService;
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart'
    show yearDayWords;

class RepeatingEntriesPage extends StatefulWidget {
  const RepeatingEntriesPage({
    super.key,
    this.service,
    this.ledger,
    this.today,
  });

  final RepeatingEntriesService? service;
  final AccountingApiService? ledger;
  final DateTime? today;

  @override
  State<RepeatingEntriesPage> createState() => _RepeatingEntriesPageState();
}

class _RepeatingEntriesPageState extends State<RepeatingEntriesPage> {
  late final RepeatingEntriesService _service =
      widget.service ?? RepeatingEntriesService.instance;
  late final AccountingApiService _ledger =
      widget.ledger ?? AccountingApiService();

  List<RepeatingEntry>? _held;
  List<Account> _accounts = const [];
  String? _trouble;
  String? _said;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(null);
    _readAccounts();
  }

  Future<void> _readAccounts() async {
    try {
      final accounts = await _ledger.getAllAccounts();
      if (mounted) setState(() => _accounts = accounts);
    } catch (_) {
      // an account is then shown by its number, and the form says there is none to choose
    }
  }

  /// Does one thing and reads everything again. What it answers is shown.
  Future<void> _do(Future<String?> Function()? change) async {
    setState(() {
      _busy = true;
      _trouble = null;
      _said = null;
    });
    try {
      final said = await change?.call();
      final held = await _service.read();
      if (!mounted) return;
      setState(() {
        _held = held;
        _said = said;
        _busy = false;
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _trouble = CouldNotRead.reasonOf(failure);
        _busy = false;
      });
    }
  }

  Future<void> _add() async {
    final entry = await showDialog<Map<String, dynamic>>(
      context: context,
      builder: (_) => RepeatingEntryForm(
        accounts: _accounts,
        today: widget.today ?? DateTime.now(),
      ),
    );
    if (entry == null) return;
    await _do(() async {
      await _service.keep(entry);
      return null;
    });
  }

  Future<String?> _post() async {
    final made = await _service.postWhatIsDue();
    return [
      made.posted == 1
          ? '1 entry was posted.'
          : '${made.posted} entries were posted.',
      ...made.waiting,
      if (made.more) 'There is more. Press the button again.',
    ].join('\n');
  }

  Future<void> _stop(RepeatingEntry one) async {
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(
          context.sayWith('Stop {description}?', {
            'description': '${one.description}',
          }),
        ),
        content: Text(
          context.say(
            'It does not come back any more, and what still waits is not posted. What is in the books stays there.',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(context.say('Cancel')),
          ),
          FilledButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(context.say('Stop it')),
          ),
        ],
      ),
    );
    if (sure != true) return;
    await _do(() async {
      await _service.stop(one.id);
      return null;
    });
  }

  String _named(String number) {
    for (final account in _accounts) {
      if (account.accountNumber == number) return account.accountName;
    }
    return number;
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    final running = [...?held?.where((one) => !one.stopped)];
    final stopped = [...?held?.where((one) => one.stopped)];
    final due = running.fold(0, (sum, one) => sum + one.waiting.length);
    return Scaffold(
      appBar: AppBar(title: Text(context.say('What comes back by itself'))),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Text(
            context.say(
              'Write down once what comes back, such as the rent. Vimbai posts it on its day.',
            ),
          ),
          const SizedBox(height: 12),
          if (_trouble != null) ...[
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
            const SizedBox(height: 12),
          ],
          if (_said != null) ...[Text(_said!), const SizedBox(height: 12)],
          if (held == null && _busy)
            const Center(child: CircularProgressIndicator()),
          if (held != null) ...[
            if (due > 0) ...[
              Text(
                due == 1
                    ? '1 is due and not in the books yet.'
                    : '$due are due and not in the books yet.',
              ),
              const SizedBox(height: 8),
              FilledButton(
                onPressed: _busy ? null : () => _do(_post),
                child: Text(context.say('Post what is due')),
              ),
              const SizedBox(height: 12),
            ],
            if (running.isEmpty) Text(context.say('Nothing yet.')),
            for (final one in running) _card(one),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: _busy ? null : _add,
              icon: const Icon(Icons.add),
              label: Text(context.say('Add one')),
            ),
            if (stopped.isNotEmpty) ...[
              const Divider(height: 32),
              Text(context.say('Stopped'), style: theme.textTheme.titleMedium),
              for (final one in stopped)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  dense: true,
                  title: Text('${one.description}, ${one.amount}'),
                  subtitle: Text(
                    context.sayWith('{posted} in the books', {
                      'posted': '${one.posted}',
                    }),
                  ),
                ),
            ],
          ],
        ],
      ),
    );
  }

  Widget _card(RepeatingEntry one) {
    final into = [
      for (final line in one.lines)
        if (!line.debit.isZero) _named(line.account),
    ];
    final from = [
      for (final line in one.lines)
        if (!line.credit.isZero) _named(line.account),
    ];
    final next = one.next;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              one.description,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            Text('${one.amount}, ${one.howOften}'),
            Text(
              context.sayWith('Into {into}, from {from}', {
                'into': into.join(', '),
                'from': from.join(', '),
              }),
            ),
            Text(
              next == null
                  ? context.say('It does not come again.')
                  : context.sayWith('Next on {day}', {
                      'day': yearDayWords(next.postsOn),
                    }),
            ),
            Text(
              context.sayWith('{posted} in the books', {
                'posted': '${one.posted}',
              }),
            ),
            for (final late in one.waiting)
              Row(
                children: [
                  Expanded(
                    child: Text(
                      context.sayWith('Due {day}', {
                        'day': yearDayWords(late.postsOn),
                      }),
                    ),
                  ),
                  TextButton(
                    onPressed: _busy
                        ? null
                        : () => _do(() async {
                            await _service.leaveOut(one.id, late.date);
                            return null;
                          }),
                    child: Text(context.say('Leave this one out')),
                  ),
                ],
              ),
            Wrap(
              children: [
                if (next != null)
                  TextButton(
                    onPressed: _busy
                        ? null
                        : () => _do(() async {
                            await _service.leaveOut(one.id, next.date);
                            return null;
                          }),
                    child: Text(context.say('Leave the next one out')),
                  ),
                TextButton(
                  onPressed: _busy ? null : () => _stop(one),
                  child: Text(context.say('Stop')),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Asks for one entry that comes back, and answers with what the engine is told.
class RepeatingEntryForm extends StatefulWidget {
  const RepeatingEntryForm({
    super.key,
    required this.accounts,
    required this.today,
  });

  final List<Account> accounts;
  final DateTime today;

  @override
  State<RepeatingEntryForm> createState() => _RepeatingEntryFormState();
}

class _RepeatingEntryFormState extends State<RepeatingEntryForm> {
  final TextEditingController _what = TextEditingController();
  final TextEditingController _amount = TextEditingController();
  Account? _into;
  Account? _from;
  String _often = 'month 1';
  String _closedDay = 'keep';
  late DateTime _first = DateTime(
    widget.today.year,
    widget.today.month,
    widget.today.day,
  );
  DateTime? _last;
  bool _lastOfMonth = false;

  static const Map<String, String> _rhythms = {
    'day 1': 'Every day',
    'week 1': 'Every week',
    'week 2': 'Every two weeks',
    'month 1': 'Every month',
    'month 3': 'Every three months',
    'month 6': 'Every six months',
    'year 1': 'Every year',
  };

  @override
  void dispose() {
    _what.dispose();
    _amount.dispose();
    super.dispose();
  }

  ExactAmount? get _figure {
    final figure = ExactAmount.tryParse(_amount.text);
    return figure == null || figure.isZero || figure.negative ? null : figure;
  }

  bool get _byMonth => _often.startsWith('month') || _often.startsWith('year');

  /// The first day is the last one of its month, and a longer month would have one after it.
  bool get _asksForLast =>
      _byMonth &&
      _first.day < 31 &&
      DateTime(_first.year, _first.month, _first.day + 1).day == 1;

  bool get _isPast => _first.isBefore(
    DateTime(widget.today.year, widget.today.month, widget.today.day),
  );

  /// The first thing that is missing, in words. Nothing when it can be kept.
  String? get _missing {
    if (_what.text.trim().isEmpty) return 'Say what it is for.';
    if (_figure == null) return 'Write the amount, like 750.00.';
    if (_into == null || _from == null) return 'Choose both accounts.';
    if (_into!.accountNumber == _from!.accountNumber) {
      return 'Choose two different accounts.';
    }
    if (_last != null && _last!.isBefore(_first)) {
      return 'The last day comes before the first.';
    }
    return null;
  }

  Map<String, dynamic> get _entry {
    final rhythm = _often.split(' ');
    final amount = _figure.toString();
    return {
      'description': _what.text.trim(),
      'unit': rhythm.first,
      'every': int.parse(rhythm.last),
      'first_date': WorkingDaysService.written(_first),
      if (_last != null) 'last_date': WorkingDaysService.written(_last!),
      if (_asksForLast && _lastOfMonth) 'last_day_of_month': true,
      'closed_day': _closedDay,
      'lines': [
        {
          'account_number': _into!.accountNumber,
          'debit': amount,
          'credit': '0',
        },
        {
          'account_number': _from!.accountNumber,
          'debit': '0',
          'credit': amount,
        },
      ],
    };
  }

  Future<void> _choose(void Function(Account) chosen) async {
    final account = await showAccountPicker(context, accounts: widget.accounts);
    if (account != null && mounted) setState(() => chosen(account));
  }

  Future<DateTime?> _pick(DateTime from) => showDatePicker(
    context: context,
    initialDate: from,
    firstDate: DateTime(2000),
    lastDate: DateTime(2100),
  );

  Widget _asked(String label, String value, VoidCallback pressed) => Padding(
    padding: const EdgeInsets.only(top: 12),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(label),
        const SizedBox(height: 4),
        OutlinedButton(onPressed: pressed, child: Text(value)),
      ],
    ),
  );

  Widget _choice(
    String label,
    String value,
    Map<String, String> all,
    void Function(String) chosen,
  ) => Padding(
    padding: const EdgeInsets.only(top: 12),
    child: DropdownButtonFormField<String>(
      isExpanded: true,
      initialValue: value,
      decoration: InputDecoration(labelText: context.say(label)),
      items: [
        for (final one in all.entries)
          DropdownMenuItem(value: one.key, child: Text(context.say(one.value))),
      ],
      onChanged: (one) {
        if (one != null) setState(() => chosen(one));
      },
    ),
  );

  @override
  Widget build(BuildContext context) {
    final missing = _missing;
    return AlertDialog(
      title: Text(context.say('What comes back')),
      content: SizedBox(
        width: 420,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TextField(
                controller: _what,
                decoration: InputDecoration(
                  labelText: context.say('What it is for'),
                  hintText: context.say('Rent'),
                ),
                onChanged: (_) => setState(() {}),
              ),
              TextField(
                controller: _amount,
                keyboardType: const TextInputType.numberWithOptions(
                  decimal: true,
                ),
                decoration: InputDecoration(labelText: context.say('Amount')),
                onChanged: (_) => setState(() {}),
              ),
              _asked(
                'What the money is for, such as Rent',
                _into?.accountName ?? context.say('Choose an account'),
                () => _choose((one) => _into = one),
              ),
              _asked(
                'Where the money comes from, such as Bank',
                _from?.accountName ?? context.say('Choose an account'),
                () => _choose((one) => _from = one),
              ),
              _choice('How often', _often, _rhythms, (one) => _often = one),
              _asked('The first day', yearDayWords(_first), () async {
                final day = await _pick(_first);
                if (day != null) setState(() => _first = day);
              }),
              if (_isPast)
                Text(
                  context.say(
                    'This day is past. Everything from then until today will be due at once.',
                  ),
                ),
              if (_asksForLast)
                CheckboxListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text(context.say('Always the last day of the month')),
                  value: _lastOfMonth,
                  onChanged: (chosen) =>
                      setState(() => _lastOfMonth = chosen ?? false),
                ),
              _asked(
                'The last day it can come back',
                _last == null
                    ? context.say('No last day')
                    : yearDayWords(_last!),
                () async {
                  final day = await _pick(_last ?? _first);
                  if (day != null) setState(() => _last = day);
                },
              ),
              if (_last != null)
                TextButton(
                  onPressed: () => setState(() => _last = null),
                  child: Text(context.say('It has no last day')),
                ),
              _choice('On a day you do not work', _closedDay, const {
                'keep': 'Post it on that day all the same',
                'next': 'Post it on the next working day',
                'previous': 'Post it on the working day before',
              }, (one) => _closedDay = one),
              if (missing != null) ...[
                const SizedBox(height: 12),
                Text(context.say(missing)),
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(context.say('Cancel')),
        ),
        FilledButton(
          onPressed: missing == null
              ? () => Navigator.of(context).pop(_entry)
              : null,
          child: Text(context.say('Keep it')),
        ),
      ],
    );
  }
}
