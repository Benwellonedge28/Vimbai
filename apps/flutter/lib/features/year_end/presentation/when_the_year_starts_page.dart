// When the Book's year starts.
//
// Many businesses have a year from April or July. Whoever changes it says whether it has always been so, or from which month on, and
// then what becomes of the months left over. The engine decides which days each year has and keeps the closed years as they were.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/trend/data/month_trend.dart'
    show monthNames;
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart';

class WhenTheYearStartsPage extends StatefulWidget {
  const WhenTheYearStartsPage({super.key, this.service, this.today});

  final FinancialYearService? service;
  final DateTime? today;

  @override
  State<WhenTheYearStartsPage> createState() => _WhenTheYearStartsPageState();
}

class _WhenTheYearStartsPageState extends State<WhenTheYearStartsPage> {
  late final FinancialYearService _service =
      widget.service ?? FinancialYearService.instance;
  late final DateTime _today = widget.today ?? DateTime.now();

  BookYears? _years;
  String? _trouble;
  int _month = 1;
  DateTime? _starts;
  bool _join = false;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _ask(() => _service.read(_today));
  }

  Future<void> _ask(Future<BookYears> Function() question) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      final years = await question();
      if (!mounted) return;
      setState(() {
        _years = years;
        _month = years.firstMonth;
        _starts = null;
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

  /// The next times the chosen month comes round, counted from the start of this year.
  List<DateTime> get _beginnings {
    final first = _years!.year.first;
    final year = _month > first.month ? first.year : first.year + 1;
    return [for (var more = 0; more < 3; more++) DateTime(year + more, _month)];
  }

  String _monthWords(DateTime month) =>
      '${monthNames[month.month - 1]} ${month.year}';

  @override
  Widget build(BuildContext context) {
    final years = _years;
    final theme = Theme.of(context);
    final changed = years != null && _month != years.firstMonth;
    return Scaffold(
      appBar: AppBar(title: const Text('When your year starts')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (years == null && _busy)
            const Center(child: CircularProgressIndicator()),
          if (years != null) ...[
            Text(
              'This year: ${years.year.words}',
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              '${yearDayWords(years.year.first)} to ${yearDayWords(years.year.last)}. '
              'The next one starts on ${yearDayWords(years.after.first)}.',
            ),
            const SizedBox(height: 20),
            DropdownButtonFormField<int>(
              key: ValueKey(years.firstMonth),
              initialValue: _month,
              decoration: const InputDecoration(
                labelText: 'The year starts in',
                border: OutlineInputBorder(),
              ),
              items: [
                for (var month = 1; month <= 12; month++)
                  DropdownMenuItem(
                    value: month,
                    child: Text(monthNames[month - 1]),
                  ),
              ],
              onChanged: _busy
                  ? null
                  : (month) => setState(() {
                      _month = month ?? _month;
                      _starts = null;
                    }),
            ),
          ],
          if (changed) ...[
            const SizedBox(height: 12),
            RadioGroup<DateTime?>(
              groupValue: _starts,
              onChanged: (starts) => setState(() => _starts = starts),
              child: Column(
                children: [
                  const RadioListTile<DateTime?>(
                    value: null,
                    title: Text('It has always been so'),
                    subtitle: Text('For a Book that has not closed a year.'),
                  ),
                  for (final month in _beginnings)
                    RadioListTile<DateTime?>(
                      value: month,
                      title: Text('From ${_monthWords(month)} on'),
                    ),
                ],
              ),
            ),
            if (_starts != null) ...[
              const SizedBox(height: 8),
              Text(
                'The months between the last full year and ${_monthWords(_starts!)}',
                style: theme.textTheme.titleSmall,
              ),
              RadioGroup<bool>(
                groupValue: _join,
                onChanged: (join) => setState(() => _join = join ?? _join),
                child: const Column(
                  children: [
                    RadioListTile<bool>(
                      value: false,
                      title: Text('are a short year of their own'),
                    ),
                    RadioListTile<bool>(
                      value: true,
                      title: Text('belong to the year before'),
                      subtitle: Text(
                        'That year is then longer than twelve months. Some countries do not allow this.',
                      ),
                    ),
                  ],
                ),
              ),
            ],
            const SizedBox(height: 12),
            FilledButton(
              onPressed: _busy
                  ? null
                  : () => _ask(
                      () => _service.change(
                        _month,
                        starts: _starts,
                        joinYearBefore: _join,
                      ),
                    ),
              child: Text(_busy ? 'Saving...' : 'Change it'),
            ),
          ],
          if (_trouble != null) ...[
            const SizedBox(height: 16),
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
          ],
        ],
      ),
    );
  }
}
