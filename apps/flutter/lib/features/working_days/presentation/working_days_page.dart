// Working days and holidays.
//
// Three things a business says once: which days of the week it works, which holidays it keeps, and which days it opens all the same. Nothing
// is filled in beforehand, because countries and businesses differ.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/other_calendars/data/other_calendars.dart';
import 'package:vimbai_mobile_client/features/trend/data/month_trend.dart'
    show monthNames;
import 'package:vimbai_mobile_client/features/working_days/data/working_days.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart'
    show yearDayWords;

class WorkingDaysPage extends StatefulWidget {
  const WorkingDaysPage({super.key, this.service, this.calendars, this.today});

  final WorkingDaysService? service;
  final OtherCalendarsService? calendars;
  final DateTime? today;

  @override
  State<WorkingDaysPage> createState() => _WorkingDaysPageState();
}

class _WorkingDaysPageState extends State<WorkingDaysPage> {
  late final WorkingDaysService _service =
      widget.service ?? WorkingDaysService.instance;
  late final DateTime _today = widget.today ?? DateTime.now();
  late int _year = _today.year;

  BusinessWeek? _held;
  Set<String> _chosen = {};
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(null);
  }

  /// Does one thing and reads everything again.
  Future<void> _do(Future<void> Function()? change) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await change?.call();
      final held = await _service.read(year: _year);
      if (!mounted) return;
      setState(() {
        _held = held;
        _chosen = {...?held.week};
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

  bool get _weekChanged {
    final week = {...?_held?.week};
    return week.length != _chosen.length || !week.containsAll(_chosen);
  }

  void _showYear(int year) {
    _year = year;
    _do(null);
  }

  Future<void> _addHoliday() async {
    var calendars = const <OtherCalendar>[];
    try {
      calendars = await (widget.calendars ?? OtherCalendarsService.instance)
          .all();
    } catch (_) {
      // the other kinds of holiday can still be added
    }
    if (!mounted) return;
    final holiday = await showDialog<Map<String, dynamic>>(
      context: context,
      builder: (_) => HolidayForm(today: _today, calendars: calendars),
    );
    if (holiday != null) await _do(() => _service.addHoliday(holiday));
  }

  Future<void> _addOpenDay() async {
    final day = await showDatePicker(
      context: context,
      helpText: context.say('A day you open although it is closed'),
      initialDate: _today,
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (day != null) await _do(() => _service.openOn(day, ''));
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Working days and holidays'))),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
            const SizedBox(height: 12),
          ],
          if (held == null && _busy)
            const Center(child: CircularProgressIndicator()),
          if (held != null) ...[
            Text(
              context.say('The days you work'),
              style: theme.textTheme.titleMedium,
            ),
            if (held.week == null)
              Text(context.say('You have not said yet which days you work.')),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 4,
              children: [
                for (final day in weekdayNames)
                  FilterChip(
                    label: Text(context.say(day)),
                    selected: _chosen.contains(day),
                    onSelected: _busy
                        ? null
                        : (chosen) => setState(
                            () =>
                                chosen ? _chosen.add(day) : _chosen.remove(day),
                          ),
                  ),
              ],
            ),
            if (_weekChanged) ...[
              const SizedBox(height: 8),
              if (held.week != null)
                Text(
                  context.say(
                    'It holds from today on. Days before keep theirs.',
                  ),
                ),
              FilledButton(
                onPressed: _busy || _chosen.isEmpty
                    ? null
                    : () => _do(
                        () => _service.workOn([
                          for (final day in weekdayNames)
                            if (_chosen.contains(day)) day,
                        ], from: _today),
                      ),
                child: Text(context.say('Keep these days')),
              ),
            ],
            const Divider(height: 32),
            Row(
              children: [
                Expanded(
                  child: Text(
                    context.sayWith('Holidays in {year}', {
                      'year': '${held.year}',
                    }),
                    style: theme.textTheme.titleMedium,
                  ),
                ),
                IconButton(
                  tooltip: context.say('The year before'),
                  onPressed: _busy ? null : () => _showYear(_year - 1),
                  icon: const Icon(Icons.chevron_left),
                ),
                IconButton(
                  tooltip: context.say('The next year'),
                  onPressed: _busy ? null : () => _showYear(_year + 1),
                  icon: const Icon(Icons.chevron_right),
                ),
              ],
            ),
            if (held.week == null && held.rules.isNotEmpty)
              Text(context.say('Say which days you work to see their dates.'))
            else if (held.holidays.isEmpty)
              Text(context.say('None.')),
            for (final one in held.holidays)
              ListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: Text(one.name),
                subtitle: Text(
                  '${one.weekday}, ${yearDayWords(one.date)}'
                  '${one.movedFrom == null ? '' : ', moved from ${yearDayWords(one.movedFrom!)}'}'
                  '${one.canDiffer ? ', expected' : ''}',
                ),
              ),
            if (held.holidays.any((one) => one.canDiffer))
              Text(
                context.say(
                  'An expected day can still be a day or two earlier or later. Once it is announced, add it under the same name as one day only.',
                ),
              ),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: _busy ? null : _addHoliday,
              icon: const Icon(Icons.add),
              label: Text(context.say('Add a holiday')),
            ),
            if (held.rules.isNotEmpty) ...[
              const SizedBox(height: 16),
              Text(
                context.say('Holidays you keep'),
                style: theme.textTheme.titleSmall,
              ),
              for (final one in held.rules) _written(one, one.name),
            ],
            const Divider(height: 32),
            Text(
              context.say('Days you open all the same'),
              style: theme.textTheme.titleMedium,
            ),
            Text(context.say('Such as a Saturday for counting stock.')),
            for (final one in held.openDays)
              _written(one, one.date == null ? '' : yearDayWords(one.date!)),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: _busy ? null : _addOpenDay,
              icon: const Icon(Icons.add),
              label: Text(context.say('Add a day')),
            ),
          ],
        ],
      ),
    );
  }

  Widget _written(WrittenDown one, String words) => ListTile(
    contentPadding: EdgeInsets.zero,
    dense: true,
    title: Text(words),
    trailing: IconButton(
      tooltip: context.sayWith('Take {words} away', {'words': '${words}'}),
      onPressed: _busy ? null : () => _do(() => _service.remove(one.id)),
      icon: const Icon(Icons.delete_outline),
    ),
  );
}

/// Asks for one holiday and answers with what the engine is told.
class HolidayForm extends StatefulWidget {
  const HolidayForm({
    super.key,
    required this.today,
    this.calendars = const [],
  });

  final DateTime today;

  /// The other calendars a holiday can follow.
  final List<OtherCalendar> calendars;

  @override
  State<HolidayForm> createState() => _HolidayFormState();
}

class _HolidayFormState extends State<HolidayForm> {
  final TextEditingController _name = TextEditingController();
  final TextEditingController _after = TextEditingController(text: '0');
  String _rule = 'each_year';
  String _which = 'first';
  String _weekday = 'Monday';
  String _tradition = 'western';
  String _moved = 'never';
  late int _month = widget.today.month;
  late int _day = widget.today.day;
  late DateTime _once = widget.today;
  late OtherCalendar? _calendar = widget.calendars.firstOrNull;
  int _otherMonth = 1;
  int _otherDay = 1;

  Map<String, String> get _rules => {
    'each_year': 'The same date every year',
    'weekday': 'A weekday of a month',
    'easter': 'So many days from Easter',
    if (widget.calendars.isNotEmpty)
      'other_calendar': 'A day of another calendar, such as Eid',
    'once': 'One day only',
  };

  static const Map<String, String> _moves = {
    'never': 'Nothing more happens',
    'from_sunday': 'From a Sunday it moves to the next working day',
    'next': 'It moves to the next working day',
    'nearest': 'It moves to the nearest working day',
  };

  int get _daysInMonth => DateTime(2000, _month + 1, 0).day;

  bool get _counts =>
      _rule == 'weekday' || _rule == 'easter' || _rule == 'other_calendar';

  /// Whether everything that is needed was said.
  bool get _complete =>
      _name.text.trim().isNotEmpty &&
      (!_counts || int.tryParse(_after.text.trim()) != null);

  @override
  void dispose() {
    _name.dispose();
    _after.dispose();
    super.dispose();
  }

  Map<String, dynamic> get _holiday => {
    'name': _name.text.trim(),
    'rule': _rule,
    if (_rule == 'each_year' || _rule == 'weekday') 'month': _month,
    if (_rule == 'each_year') 'day': _day,
    if (_rule == 'weekday') ...{'which': _which, 'weekday': _weekday},
    if (_rule == 'easter') 'tradition': _tradition,
    if (_rule == 'other_calendar') ...{
      'calendar': _calendar!.code,
      'month': _otherMonth,
      'day': _otherDay,
    },
    if (_counts) 'days_after': int.parse(_after.text.trim()),
    if (_rule == 'once') 'date': WorkingDaysService.written(_once),
    'moved': _moved,
  };

  Widget _choice<T>(
    String label,
    T value,
    Map<T, String> all,
    void Function(T) chosen,
  ) => Padding(
    padding: const EdgeInsets.only(top: 12),
    child: DropdownButtonFormField<T>(
      key: ValueKey('$label ${all.length}'),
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

  Future<void> _pick() async {
    final day = await showDatePicker(
      context: context,
      initialDate: _once,
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (day != null) setState(() => _once = day);
  }

  @override
  Widget build(BuildContext context) {
    final months = {
      for (var month = 1; month <= 12; month++) month: monthNames[month - 1],
    };
    return AlertDialog(
      title: Text(context.say('Add a holiday')),
      content: SizedBox(
        width: 420,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: _name,
                decoration: InputDecoration(labelText: context.say('Its name')),
                onChanged: (_) => setState(() {}),
              ),
              _choice('When it is', _rule, _rules, (one) => _rule = one),
              if (_rule == 'weekday') ...[
                _choice('Which one', _which, const {
                  'first': 'The first',
                  'second': 'The second',
                  'third': 'The third',
                  'fourth': 'The fourth',
                  'last': 'The last',
                }, (one) => _which = one),
                _choice('Weekday', _weekday, {
                  for (final day in weekdayNames) day: day,
                }, (one) => _weekday = one),
              ],
              if (_rule == 'each_year' || _rule == 'weekday')
                _choice('Month', _month, months, (one) {
                  _month = one;
                  if (_day > _daysInMonth) _day = _daysInMonth;
                }),
              if (_rule == 'each_year')
                _choice('Day', _day, {
                  for (var day = 1; day <= _daysInMonth; day++) day: '$day',
                }, (one) => _day = one),
              if (_rule == 'easter')
                _choice('Which Easter', _tradition, const {
                  'western': 'Western churches',
                  'orthodox': 'Orthodox churches',
                }, (one) => _tradition = one),
              if (_rule == 'other_calendar') ...[
                _choice(
                  'Which calendar',
                  _calendar!,
                  {for (final one in widget.calendars) one: one.name},
                  (one) {
                    _calendar = one;
                    _otherMonth = 1;
                  },
                ),
                _choice(
                  context.sayWith('Month of the {calendar} calendar', {
                    'calendar': _calendar!.name,
                  }),
                  _otherMonth,
                  {
                    for (var one = 1; one <= _calendar!.months.length; one++)
                      one: _calendar!.months[one - 1],
                  },
                  (one) => _otherMonth = one,
                ),
                _choice('Day of that month', _otherDay, {
                  for (var one = 1; one <= 31; one++) one: '$one',
                }, (one) => _otherDay = one),
              ],
              if (_counts)
                TextField(
                  controller: _after,
                  keyboardType: const TextInputType.numberWithOptions(
                    signed: true,
                  ),
                  decoration: InputDecoration(
                    labelText: context.say('Days after it'),
                    helperText: _rule == 'easter'
                        ? context.say(
                            'Good Friday is -2 and Easter Monday is 1',
                          )
                        : context.say(
                            '0 is the day itself and 1 is the day after',
                          ),
                  ),
                  onChanged: (_) => setState(() {}),
                ),
              if (_rule == 'once')
                Padding(
                  padding: const EdgeInsets.only(top: 12),
                  child: OutlinedButton(
                    onPressed: _pick,
                    child: Text(yearDayWords(_once)),
                  ),
                ),
              _choice(
                'When it is on a day you do not work',
                _moved,
                _moves,
                (one) => _moved = one,
              ),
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
          onPressed: _complete
              ? () => Navigator.of(context).pop(_holiday)
              : null,
          child: Text(context.say('Add it')),
        ),
      ],
    );
  }
}
