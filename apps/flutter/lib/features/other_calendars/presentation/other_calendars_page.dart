// One day in the calendars of the world.
//
// Choose a day, or write one as another calendar has it, and see how every calendar calls it.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/other_calendars/data/other_calendars.dart';
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart'
    show yearDayWords;

const List<String> _eras = ['Reiwa', 'Heisei', 'Showa', 'Taisho', 'Meiji'];

class OtherCalendarsPage extends StatefulWidget {
  const OtherCalendarsPage({super.key, this.service});

  final OtherCalendarsService? service;

  @override
  State<OtherCalendarsPage> createState() => _OtherCalendarsPageState();
}

class _OtherCalendarsPageState extends State<OtherCalendarsPage> {
  late final OtherCalendarsService _service =
      widget.service ?? OtherCalendarsService.instance;
  final TextEditingController _year = TextEditingController();
  final TextEditingController _dayOf = TextEditingController();

  DayInCalendars? _day;
  List<OtherCalendar> _all = const [];
  OtherCalendar? _from;
  int _month = 1;
  String _era = _eras.first;
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _ask(() async {
      _all = await _service.all();
      return _service.day();
    });
  }

  @override
  void dispose() {
    _year.dispose();
    _dayOf.dispose();
    super.dispose();
  }

  Future<void> _ask(Future<DayInCalendars> Function() question) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      final day = await question();
      if (!mounted) return;
      setState(() {
        _day = day;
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

  Future<void> _pick() async {
    final day = await showDatePicker(
      context: context,
      initialDate: _day?.date,
      firstDate: DateTime(1),
      lastDate: DateTime(9999, 12, 31),
    );
    if (day != null) await _ask(() => _service.day(day));
  }

  int? _number(TextEditingController box) => int.tryParse(box.text.trim());

  bool get _complete => _number(_year) != null && _number(_dayOf) != null;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final day = _day;
    final from = _from;
    return Scaffold(
      appBar: AppBar(title: const Text('A day in other calendars')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          if (day != null) ...[
            Text(
              '${day.weekday}, ${yearDayWords(day.date)}',
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: _busy ? null : _pick,
              icon: const Icon(Icons.calendar_today_outlined),
              label: const Text('Choose another day'),
            ),
            for (final one in day.calendars)
              ListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: Text(one.written ?? 'Not known for this day'),
                subtitle: Text(
                  one.canDiffer && one.written != null
                      ? '${one.name}. It can be a day or two earlier or later.'
                      : one.name,
                ),
              ),
          ],
          if (_all.isNotEmpty) ...[
            const Divider(height: 32),
            Text(
              'Find a day of another calendar',
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<OtherCalendar>(
              isExpanded: true,
              initialValue: from,
              decoration: const InputDecoration(labelText: 'Calendar'),
              items: [
                for (final one in _all)
                  DropdownMenuItem(value: one, child: Text(one.name)),
              ],
              onChanged: (one) => setState(() {
                _from = one;
                _month = 1;
              }),
            ),
            if (from != null) ...[
              if (from.code == 'japanese') ...[
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: _era,
                  decoration: const InputDecoration(labelText: 'Era'),
                  items: [
                    for (final one in _eras)
                      DropdownMenuItem(value: one, child: Text(one)),
                  ],
                  onChanged: (one) => setState(() => _era = one ?? _era),
                ),
              ],
              const SizedBox(height: 12),
              DropdownButtonFormField<int>(
                key: ValueKey(from.code),
                isExpanded: true,
                initialValue: _month,
                decoration: const InputDecoration(labelText: 'Month'),
                items: [
                  for (var one = 1; one <= from.months.length; one++)
                    DropdownMenuItem(
                      value: one,
                      child: Text(from.months[one - 1]),
                    ),
                ],
                onChanged: (one) => setState(() => _month = one ?? _month),
              ),
              TextField(
                controller: _dayOf,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(labelText: 'Day'),
                onChanged: (_) => setState(() {}),
              ),
              TextField(
                controller: _year,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(labelText: 'Year'),
                onChanged: (_) => setState(() {}),
              ),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: _busy || !_complete
                    ? null
                    : () => _ask(
                        () => _service.dayOf(
                          from.code,
                          year: _number(_year)!,
                          month: _month,
                          day: _number(_dayOf)!,
                          era: from.code == 'japanese' ? _era : '',
                        ),
                      ),
                child: const Text('Find it'),
              ),
            ],
          ],
        ],
      ),
    );
  }
}
