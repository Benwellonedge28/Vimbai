// Payroll: who is paid, what comes off, what the month costs, and putting it into the books.
//
// Everything taken off somebody's pay is something a person entered here. The page has no rate of its own and says so,
// because a tax rate nobody chose is worse than none: it looks like the law.
//
// The arithmetic is the engine's and the run is kept by the engine, so the month can be worked out today, looked at
// again tomorrow and approved then. The figures on the screen are the ones that will be posted: change anything in the
// form and the page asks for the run to be worked out again before it can go into the books.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/payroll/data/payroll_service.dart';
import 'package:vimbai_mobile_client/core/widgets/whole_amount.dart';

class PayrollPage extends StatefulWidget {
  const PayrollPage({super.key, this.service, this.clock});

  /// A test passes its own service so the page can be exercised without a server.
  final PayrollService? service;

  /// A test fixes the month, so "this month" does not depend on the day it runs.
  final DateTime? clock;

  @override
  State<PayrollPage> createState() => _PayrollPageState();
}

/// The names this page gives the lines it has a box for. A run is read back by them.
const String _pay = 'Pay';
const String _incomeTax = 'Income tax';
const String _medicalAid = 'Medical aid';
const String _otherDeductions = 'Other deductions';

/// An amount typed by a person, counted exactly, or null for a box left empty.
///
/// Spaces and thousands separators are dropped because people write 10,000 and mean ten thousand. Anything left that is
/// not a number is refused by name: silently treating "10k" as zero would pay somebody nothing.
ExactAmount? _figure(TextEditingController box, String what) {
  final cleaned = box.text.replaceAll(RegExp('[, %]'), '');
  if (cleaned.isEmpty) return null;
  final amount = ExactAmount.tryParse(cleaned);
  if (amount == null) {
    throw Exception('$what is not an amount: "${box.text.trim()}".');
  }
  if (amount.isNegative) throw Exception('$what cannot be less than nothing.');
  return amount;
}

/// One person in the form.
class _PersonRow {
  _PersonRow([PayrollPerson? stated]) : personId = stated?.personId ?? '' {
    name.text = stated?.name ?? '';
    for (final item in stated?.items ?? const <PayItem>[]) {
      final box = _boxes[(item.name, item.kind)];
      if (box != null && item.amount != null) {
        box.text = item.amount!.toDecimalString();
      } else {
        extras.add(item);
      }
    }
  }

  final String personId;
  final TextEditingController name = TextEditingController();
  final TextEditingController gross = TextEditingController();
  final TextEditingController tax = TextEditingController();
  final TextEditingController medical = TextEditingController();
  final TextEditingController other = TextEditingController();

  /// Lines the run came with that this form has no box for. They are shown and sent back as they were.
  final List<PayItem> extras = [];

  late final Map<(String, PayItemKind), TextEditingController> _boxes = {
    (_pay, PayItemKind.earning): gross,
    (_incomeTax, PayItemKind.incomeTax): tax,
    (_medicalAid, PayItemKind.medicalAid): medical,
    (_otherDeductions, PayItemKind.other): other,
  };

  bool get isEmpty =>
      name.text.trim().isEmpty &&
      extras.isEmpty &&
      _boxes.values.every((box) => box.text.trim().isEmpty);

  PayrollPerson read() {
    final who = name.text.trim();
    if (who.isEmpty) {
      throw Exception('One of the people on this run has no name.');
    }
    final items = [
      for (final MapEntry(key: (what, kind), value: box) in _boxes.entries)
        if (_figure(box, '$who\'s ${what.toLowerCase()}') case final amount?)
          PayItem(name: what, kind: kind, amount: amount),
      ...extras,
    ];
    if (!items.any((item) => item.kind == PayItemKind.earning)) {
      throw Exception('Say what $who is paid, or clear their row.');
    }
    return PayrollPerson(name: who, personId: personId, items: items);
  }

  void dispose() {
    name.dispose();
    for (final box in _boxes.values) {
      box.dispose();
    }
  }
}

/// One line that applies to everybody.
class _SharedRow {
  _SharedRow([PayItem? stated])
    : kind = stated?.kind ?? PayItemKind.socialSecurity {
    name.text = stated?.name ?? '';
    percent.text = stated?.percent?.toDecimalString() ?? '';
    amount.text = stated?.amount?.toDecimalString() ?? '';
    upTo.text = stated?.upTo?.toDecimalString() ?? '';
  }

  PayItemKind kind;
  final TextEditingController name = TextEditingController();
  final TextEditingController percent = TextEditingController();
  final TextEditingController amount = TextEditingController();
  final TextEditingController upTo = TextEditingController();

  bool get isEmpty =>
      [name, percent, amount, upTo].every((box) => box.text.trim().isEmpty);

  PayItem read() {
    final what = name.text.trim();
    if (what.isEmpty) {
      throw Exception('One of the lines for everybody has no name.');
    }
    final rate = _figure(percent, '$what\'s percentage');
    final fixed = _figure(amount, '$what\'s amount');
    if ((rate == null) == (fixed == null)) {
      throw Exception(
        'Give $what either a percentage or an amount, and not both.',
      );
    }
    return PayItem(
      name: what,
      kind: kind,
      percent: rate,
      amount: fixed,
      upTo: _figure(upTo, '$what\'s ceiling'),
    );
  }

  void dispose() {
    for (final box in [name, percent, amount, upTo]) {
      box.dispose();
    }
  }
}

class _PayrollPageState extends State<PayrollPage> {
  late final PayrollService _payroll =
      widget.service ?? PayrollService.instance;

  late final TextEditingController _period;
  final List<_SharedRow> _everyone = [];
  final List<_PersonRow> _people = [_PersonRow()];
  bool _extraPayment = false;

  /// The runs this month already has.
  List<PayrollRun> _month = const [];

  /// The run on the screen, and whether the form has moved on from it.
  PayrollRun? _run;
  bool _changed = false;

  /// The reference a new run is being opened under. It is kept while an attempt is repeated, so a request that was
  /// received and never answered finds its run instead of opening a second.
  String? _reference;

  /// What the books recorded, once the run is in them.
  PostedPayroll? _recorded;

  bool _busy = false;
  String? _problem;

  @override
  void initState() {
    super.initState();
    final now = widget.clock ?? DateTime.now();
    _period = TextEditingController(text: _monthOf(now));
    _readTheMonth();
  }

  @override
  void dispose() {
    _period.dispose();
    for (final row in _everyone) {
      row.dispose();
    }
    for (final row in _people) {
      row.dispose();
    }
    super.dispose();
  }

  static String _monthOf(DateTime day) =>
      '${day.year}-${day.month.toString().padLeft(2, '0')}';

  /// The month in the box, or null while it is not one yet.
  String? get _asked {
    final text = _period.text.trim();
    return RegExp(r'^\d{4}-(0[1-9]|1[0-2])$').hasMatch(text) ? text : null;
  }

  String? get _monthBefore {
    final asked = _asked;
    if (asked == null) return null;
    final parts = asked.split('-');
    return _monthOf(DateTime(int.parse(parts[0]), int.parse(parts[1]) - 1));
  }

  /// Do one thing at a time, and say in words why it did not work.
  Future<void> _doing(Future<void> Function() work) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _problem = null;
    });
    try {
      await work();
    } catch (failure) {
      if (mounted) setState(() => _problem = CouldNotRead.reasonOf(failure));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _readTheMonth() async {
    final asked = _asked;
    setState(() => _month = const []);
    if (asked == null) return;
    try {
      final held = await _payroll.runs(asked);
      // the month may have been changed again while this was on its way
      if (mounted && asked == _asked) setState(() => _month = held);
    } catch (failure) {
      if (mounted && asked == _asked) {
        setState(
          () => _problem =
              'The pay runs of $asked could not be read: ${CouldNotRead.reasonOf(failure)}',
        );
      }
    }
  }

  void _monthChanged() {
    setState(() {
      // a run belongs to its month, so another month is another run. The form is kept
      _leaveTheRun();
      _problem = null;
    });
    _readTheMonth();
  }

  void _leaveTheRun() {
    _run = null;
    _changed = false;
    _reference = null;
    _recorded = null;
  }

  void _edited() {
    if (_run != null && !_changed) setState(() => _changed = true);
  }

  void _show(PayrollRun run) => setState(() {
    _run = run;
    _changed = false;
    if (!run.isPosted) _recorded = null;
  });

  /// Put what a run was stated from into the form.
  void _fill(PayrollRun run) {
    for (final row in _everyone) {
      row.dispose();
    }
    for (final row in _people) {
      row.dispose();
    }
    _everyone
      ..clear()
      ..addAll(run.statedForEveryone.map(_SharedRow.new));
    _people
      ..clear()
      ..addAll(run.statedPeople.map(_PersonRow.new));
    if (_people.isEmpty) _people.add(_PersonRow());
  }

  Future<void> _openRun(PayrollRun listed) => _doing(() async {
    final run = await _payroll.open(listed.id);
    final recorded = run.isPosted ? await _recordedOf(run) : null;
    if (!mounted) return;
    setState(() {
      _fill(run);
      _extraPayment = run.runType == 'supplementary';
      _recorded = recorded;
    });
    _show(run);
  });

  /// The accounts and the date are worth showing and not worth failing over: the run is in the books either way.
  Future<PostedPayroll?> _recordedOf(PayrollRun run) async {
    try {
      return await _payroll.inTheBooks(run);
    } catch (_) {
      return null;
    }
  }

  Future<void> _startFromTheMonthBefore() => _doing(() async {
    final before = _monthBefore!;
    final held = (await _payroll.runs(
      before,
    )).where((run) => run.runType == 'regular' && run.status != 'cancelled');
    if (held.isEmpty) {
      throw Exception('There is no pay run for $before to start from.');
    }
    final run = await _payroll.open(held.last.id);
    if (!mounted) return;
    setState(() {
      _fill(run);
      _changed = _run != null;
    });
  });

  /// `PAY 2026-11`, or the next one free when the month already has that.
  Future<String> _freeReference(String period) async {
    final taken = {
      for (final run in await _payroll.runs(period)) run.reference,
    };
    var reference = 'PAY $period';
    for (var next = 2; taken.contains(reference); next++) {
      reference = 'PAY $period ($next)';
    }
    return reference;
  }

  Future<void> _workItOut() => _doing(() async {
    final period = _asked;
    if (period == null) {
      throw Exception('Say which month this payroll is for, as 2026-11.');
    }
    final forEveryone = [
      for (final row in _everyone)
        if (!row.isEmpty) row.read(),
    ];
    final people = [
      for (final row in _people)
        if (!row.isEmpty) row.read(),
    ];
    if (people.isEmpty) {
      throw Exception(
        'Add at least one person and what they are paid, then work out the run.',
      );
    }
    final held = _run;
    final PayrollRun run;
    if (held != null) {
      run = await _payroll.change(
        held,
        forEveryone: forEveryone,
        people: people,
      );
    } else {
      run = await _payroll.workOut(
        period: period,
        reference: _reference ??= await _freeReference(period),
        forEveryone: forEveryone,
        people: people,
        extraPayment: _extraPayment,
      );
    }
    if (!mounted) return;
    _show(run);
    await _readTheMonth();
  });

  /// Approve the figures on the screen and put them into the books.
  ///
  /// Nothing here moves money: the wages that were actually paid belong in the cash book, and this says what the month
  /// cost and what it owes.
  Future<void> _postTheRun(PayrollRun shown) async {
    if (await _confirm(shown) != true || !mounted) return;
    await _doing(() async {
      var run = shown;
      try {
        if (run.status == 'draft') run = await _payroll.approve(run);
        run = await _payroll.post(run);
      } catch (_) {
        // show the run as the engine has it now, so the next attempt is made on that and not on what this page remembers
        final now = await _payroll.open(run.id).catchError((_) => run);
        if (mounted) _show(now);
        if (!now.isPosted) rethrow;
        run = now;
      }
      final recorded = await _recordedOf(run);
      if (!mounted) return;
      _show(run);
      setState(() => _recorded = recorded);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('The payroll for ${run.period} is in the books.'),
        ),
      );
      await _readTheMonth();
    });
  }

  Future<void> _cancelTheRun(PayrollRun run) => _doing(() async {
    await _payroll.cancel(run);
    if (!mounted) return;
    // the form is kept, so the month can be worked out again from what was typed
    setState(_leaveTheRun);
    await _readTheMonth();
  });

  /// What the month will say, in the terms of the business rather than the ledger, before it is written.
  Future<bool?> _confirm(PayrollRun run) => showDialog<bool>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text('Post the wages for ${run.period}'),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(_whatItPosts(run)),
            const SizedBox(height: 8),
            Text(
              'This approves the run and puts it into the books. No money moves. Reference ${run.reference}; once it '
              'is in the books it cannot be edited.',
              style: Theme.of(ctx).textTheme.bodySmall,
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(ctx).pop(false),
          child: const Text('Not now'),
        ),
        ElevatedButton(
          onPressed: () => Navigator.of(ctx).pop(true),
          child: const Text('Post it'),
        ),
      ],
    ),
  );

  String _whatItPosts(PayrollRun run) =>
      'The work cost ${run.cost}: ${run.gross} of wages and ${run.employer} the business adds on top. '
      '${run.net} is owed to the staff, and ${run.withheld + run.employer} is held for the tax authority, the pension '
      'fund and anybody else it is owed to.';

  static String _statusWords(PayrollRun run) => switch (run.status) {
    'draft' => 'worked out, not approved',
    'approved' => 'approved, not in the books yet',
    'posting' => 'being put into the books',
    'posted' => 'in the books',
    'cancelled' => 'cancelled',
    final other => other,
  };

  @override
  Widget build(BuildContext context) {
    final run = _run;
    final small = Theme.of(context).textTheme.bodySmall;
    final heading = Theme.of(context).textTheme.titleMedium;
    final canChange = run == null || run.isOpen;
    return Scaffold(
      appBar: AppBar(title: const Text('Payroll')),
      // A form and the answer it produced, built eagerly: the whole month's figures belong to one page, and a list that
      // throws away the part below the fold would lose the answer the moment the person scrolls back up to fix a name.
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TextField(
              controller: _period,
              enabled: !_busy,
              onChanged: (_) => _monthChanged(),
              decoration: const InputDecoration(
                labelText: 'Month',
                helperText: 'The payroll period, as 2026-11',
              ),
            ),
            for (final held in _month)
              ListTile(
                contentPadding: EdgeInsets.zero,
                selected: held.id == run?.id,
                title: Text(held.reference),
                subtitle: Text(
                  '${_statusWords(held)} · ${_headcount(held)} · costs ${held.cost}',
                ),
                trailing: const Icon(Icons.chevron_right),
                onTap: _busy ? null : () => _openRun(held),
              ),
            if (canChange && _monthBefore != null)
              Align(
                alignment: Alignment.centerLeft,
                child: TextButton.icon(
                  onPressed: _busy ? null : _startFromTheMonthBefore,
                  icon: const Icon(Icons.history),
                  label: Text('Start from $_monthBefore'),
                ),
              ),
            const SizedBox(height: 16),
            Text('For everybody', style: heading),
            const SizedBox(height: 4),
            Text(
              'What comes off everybody\'s pay, such as pension or social security, and what the business pays on top. '
              'Nothing is taken off unless you enter it here or under a person, so check the rates you use.',
              style: small,
            ),
            for (final row in _everyone) _sharedFields(row, canChange),
            if (canChange)
              Align(
                alignment: Alignment.centerLeft,
                child: TextButton.icon(
                  onPressed: () => setState(() => _everyone.add(_SharedRow())),
                  icon: const Icon(Icons.add),
                  label: const Text('Another line for everybody'),
                ),
              ),
            const SizedBox(height: 16),
            Text('Who is paid', style: heading),
            const SizedBox(height: 4),
            Text(
              'Gross pay, and what comes off this person alone. An amount here takes the place of a line of the same name '
              'for everybody, so enter 0 for somebody who does not pay it.',
              style: small,
            ),
            for (final row in _people) _personFields(row, canChange),
            if (canChange)
              Align(
                alignment: Alignment.centerLeft,
                child: TextButton.icon(
                  onPressed: () => setState(() => _people.add(_PersonRow())),
                  icon: const Icon(Icons.person_add_alt),
                  label: const Text('Another person'),
                ),
              ),
            if (run == null)
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                value: _extraPayment,
                onChanged: (on) => setState(() {
                  _extraPayment = on;
                  _reference = null;
                }),
                title: const Text('An extra payment'),
                subtitle: const Text(
                  'For people already paid for this month, such as a bonus',
                ),
              ),
            const SizedBox(height: 8),
            if (canChange)
              ElevatedButton(
                onPressed: _busy ? null : _workItOut,
                child: Text(
                  run == null ? 'Work out the run' : 'Work it out again',
                ),
              )
            else
              OutlinedButton(
                onPressed: _busy ? null : () => setState(_leaveTheRun),
                child: const Text('Start another run'),
              ),
            if (_busy) ...[
              const SizedBox(height: 12),
              const LinearProgressIndicator(),
            ],
            if (_problem != null) ...[
              const SizedBox(height: 12),
              Text(_problem!, style: Theme.of(context).textTheme.bodyMedium),
            ],
            if (run != null) ...[const SizedBox(height: 20), _answer(run)],
          ],
        ),
      ),
    );
  }

  static String _headcount(PayrollRun run) =>
      '${run.people} ${run.people == 1 ? 'person' : 'people'}';

  Widget _box(
    TextEditingController box,
    String label,
    bool enabled, {
    bool money = true,
  }) => TextField(
    controller: box,
    enabled: enabled && !_busy,
    onChanged: (_) => _edited(),
    keyboardType: money
        ? const TextInputType.numberWithOptions(decimal: true)
        : null,
    decoration: InputDecoration(labelText: label),
  );

  Widget _sharedFields(_SharedRow row, bool enabled) => Card(
    key: ObjectKey(row),
    margin: const EdgeInsets.only(top: 12),
    child: Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        children: [
          _box(row.name, 'What it is called', enabled, money: false),
          DropdownButtonFormField<PayItemKind>(
            initialValue: row.kind,
            isExpanded: true,
            decoration: const InputDecoration(labelText: 'What it does'),
            items: [
              for (final kind in PayItemKind.values)
                DropdownMenuItem(value: kind, child: Text(kind.label)),
            ],
            onChanged: enabled && !_busy
                ? (kind) {
                    row.kind = kind ?? row.kind;
                    _edited();
                  }
                : null,
          ),
          _box(row.percent, 'Percent of gross pay', enabled),
          _box(row.upTo, 'On no more pay than (if there is a limit)', enabled),
          _box(row.amount, 'Or a fixed amount', enabled),
          if (enabled)
            Align(
              alignment: Alignment.centerRight,
              child: TextButton(
                onPressed: _busy ? null : () => _remove(_everyone, row),
                child: const Text('Remove'),
              ),
            ),
        ],
      ),
    ),
  );

  void _remove<T>(List<T> rows, T row) {
    setState(() => rows.remove(row));
    _edited();
    // the boxes are still on the screen until the next frame, so what they write into goes after it
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (row is _SharedRow) row.dispose();
      if (row is _PersonRow) row.dispose();
    });
  }

  Widget _personFields(_PersonRow row, bool enabled) => Card(
    key: ObjectKey(row),
    margin: const EdgeInsets.only(top: 12),
    child: Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          _box(row.name, 'Name', enabled, money: false),
          _box(row.gross, 'Gross pay', enabled),
          _box(row.tax, 'Income tax (if any)', enabled),
          _box(row.medical, 'Medical aid (if any)', enabled),
          _box(row.other, 'Other deductions (if any)', enabled),
          for (final item in row.extras)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                'Also: ${item.name}, ${_sizeOf(item)}. ${item.kind.label}.',
              ),
            ),
          if (enabled && _people.length > 1)
            Align(
              alignment: Alignment.centerRight,
              child: TextButton(
                onPressed: _busy ? null : () => _remove(_people, row),
                child: const Text('Remove'),
              ),
            ),
        ],
      ),
    ),
  );

  static String _sizeOf(PayItem item) =>
      item.percent == null ? '${item.amount}' : '${item.percent}% of gross pay';

  Widget _answer(PayrollRun run) {
    final theme = Theme.of(context).textTheme;
    final ready = !_changed && !_busy && run.addsUp;
    final recorded = _recorded;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          'This payroll costs ${run.cost} ${run.currency}'.trim(),
          style: theme.titleLarge,
        ),
        const SizedBox(height: 4),
        Text(
          '${run.reference}: ${_statusWords(run)}. ${_headcount(run)}, ${run.period}.',
          style: theme.bodySmall,
        ),
        const SizedBox(height: 12),
        _total('Gross pay', run.gross),
        for (final MapEntry(key: kind, value: amount) in run.heldFor.entries)
          if (!amount.isZero) _total(kind.label, amount),
        _total('Net pay out', run.net),
        const Divider(height: 24),
        _total('Paid by the business on top', run.employer),
        _total('Cost to the business', run.cost),
        const SizedBox(height: 20),
        Text('What each person gets', style: theme.titleMedium),
        const SizedBox(height: 8),
        for (final slip in run.payslips) _payslip(slip),
        const SizedBox(height: 20),
        Text('What this posts', style: theme.titleMedium),
        const SizedBox(height: 8),
        Text(_whatItPosts(run), style: theme.bodyMedium),
        const SizedBox(height: 6),
        Text(
          'Dated the last day of ${run.period}. No money moves: the wages that were paid belong in the cash book.',
          style: theme.bodySmall,
        ),
        if (_changed)
          const Padding(
            padding: EdgeInsets.only(top: 8),
            child: Text(
              'You have changed something since. Work the run out again before it goes into the books.',
            ),
          ),
        if (!run.addsUp)
          const Padding(
            padding: EdgeInsets.only(top: 8),
            child: Text(
              'These figures do not add up, so they will not be posted.',
            ),
          ),
        const SizedBox(height: 12),
        if (run.isPosted)
          const ElevatedButton(onPressed: null, child: Text('In the books'))
        else if (run.status != 'cancelled')
          ElevatedButton(
            onPressed: ready ? () => _postTheRun(run) : null,
            child: const Text('Post it to the books'),
          ),
        if (run.isOpen)
          TextButton(
            onPressed: _busy ? null : () => _cancelTheRun(run),
            child: const Text('Cancel this run'),
          ),
        if (run.isPosted && recorded != null) ...[
          const SizedBox(height: 16),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('The books now say', style: theme.titleSmall),
                  const SizedBox(height: 6),
                  Text(
                    '${recorded.period} · reference ${recorded.reference}, dated ${recorded.entryDate}. '
                    'Gross wages ${_plain(recorded.grossWages)}, ${_plain(recorded.withheld)} withheld, '
                    '${_plain(recorded.netPay)} owed to staff.',
                  ),
                  const SizedBox(height: 4),
                  Text(
                    'Employing people cost ${_plain(recorded.totalCost)} once the employer\'s own '
                    '${_plain(recorded.employerContributions)} is counted. The wages sit in account '
                    '${recorded.wagesAccount}, what is held for others in ${recorded.deductionsAccount}, and what the '
                    'staff are owed in ${recorded.netAccount}.',
                    style: theme.bodySmall,
                  ),
                ],
              ),
            ),
          ),
        ],
      ],
    );
  }

  static String _plain(String amount) =>
      ExactAmount.fromJson(amount).toDecimalString();

  Widget _payslip(Payslip slip) => Card(
    margin: const EdgeInsets.only(bottom: 8),
    child: Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(slip.name, style: Theme.of(context).textTheme.titleSmall),
          const SizedBox(height: 4),
          Text(
            'Gross ${slip.gross}, ${slip.withheld} off, takes home ${slip.net}',
          ),
          if (slip.lines.length > 1)
            Padding(
              padding: const EdgeInsets.only(top: 2),
              child: Text(
                [
                  for (final line in slip.lines)
                    '${line.name} ${line.amount}'
                        '${line.kind == PayItemKind.employer ? ' (paid by the business)' : ''}',
                ].join(' · '),
                style: Theme.of(context).textTheme.bodySmall,
              ),
            ),
        ],
      ),
    ),
  );

  Widget _total(String label, ExactAmount amount) => Padding(
    padding: const EdgeInsets.only(bottom: 4),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Expanded(child: Text(label)),
        WholeAmount(child: Text(amount.toDecimalString())),
      ],
    ),
  );
}
