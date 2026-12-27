// Where the business is.
//
// It decides when a day starts and a month ends. The zones with the same time as this device come first, because the business is most likely
// in one of them. Nothing is chosen before a person chooses it.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/time_zone/data/time_zone.dart';
import 'package:vimbai_mobile_client/features/year_end/data/financial_year.dart'
    show yearDayWords;

class TimeZonePage extends StatefulWidget {
  const TimeZonePage({super.key, this.service, this.deviceAhead});

  final TimeZoneService? service;

  /// How far this device's clock is ahead of universal time.
  final Duration? deviceAhead;

  @override
  State<TimeZonePage> createState() => _TimeZonePageState();
}

class _TimeZonePageState extends State<TimeZonePage> {
  late final TimeZoneService _service =
      widget.service ?? TimeZoneService.instance;
  late final int _device =
      (widget.deviceAhead ?? DateTime.now().timeZoneOffset).inSeconds;
  final TextEditingController _search = TextEditingController();

  ZoneClock? _held;
  List<ZoneClock> _all = const [];
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {
      _all = await _service.all();
      return _service.read();
    });
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  Future<void> _do(Future<ZoneClock> Function() ask) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      final held = await ask();
      if (!mounted) return;
      setState(() {
        _held = held;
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

  List<ZoneClock> get _shown {
    final words = _search.text.trim().toLowerCase().replaceAll(' ', '_');
    if (words.isEmpty) {
      return [
        for (final one in _all)
          if (one.aheadSeconds == _device) one,
      ];
    }
    return [
      for (final one in _all)
        if (one.zone!.toLowerCase().contains(words)) one,
    ];
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    final shown = _shown;
    return Scaffold(
      appBar: AppBar(title: const Text('Where your business is')),
      body: CustomScrollView(
        slivers: [
          SliverPadding(
            padding: const EdgeInsets.all(16),
            sliver: SliverList.list(
              children: [
                const Text(
                  'This decides when your day starts and your month ends.',
                ),
                const SizedBox(height: 12),
                if (_trouble != null) ...[
                  Text(
                    _trouble!,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                  const SizedBox(height: 12),
                ],
                if (_busy) const LinearProgressIndicator(),
                if (held != null) ...[
                  Text(
                    held.zone == null
                        ? 'You have not said where you are yet.'
                        : ZoneClock.words(held.zone!),
                    style: theme.textTheme.titleMedium,
                  ),
                  Text(
                    held.zone == null
                        ? 'Until then Vimbai uses universal time (UTC). There it is ${held.time} on ${yearDayWords(held.date)}.'
                        : 'It is ${held.time} on ${yearDayWords(held.date)}.',
                  ),
                  const Divider(height: 32),
                ],
                TextField(
                  controller: _search,
                  decoration: const InputDecoration(
                    labelText: 'Find a city',
                    helperText: 'Such as Harare, London or New York',
                    prefixIcon: Icon(Icons.search),
                  ),
                  onChanged: (_) => setState(() {}),
                ),
                const SizedBox(height: 16),
                if (_all.isNotEmpty)
                  Text(
                    _search.text.trim().isEmpty
                        ? 'Places with the same time as this device'
                        : shown.isEmpty
                        ? 'None found. Try the largest city near you.'
                        : 'Places found',
                    style: theme.textTheme.titleSmall,
                  ),
              ],
            ),
          ),
          SliverList.builder(
            itemCount: shown.length,
            itemBuilder: (context, place) {
              final one = shown[place];
              final chosen = one.zone == held?.zone;
              return ListTile(
                title: Text(ZoneClock.words(one.zone!)),
                subtitle: Text('${one.time}, UTC${one.ahead}'),
                trailing: chosen ? const Icon(Icons.check) : null,
                onTap: _busy || chosen
                    ? null
                    : () => _do(() => _service.choose(one.zone!)),
              );
            },
          ),
        ],
      ),
    );
  }
}
