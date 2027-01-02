// The accounting standard a Book reports under.
//
// A person picks a standard the engine holds, or describes the Book's own basis. The page shows the edition that applies this year
// and any later edition already issued, and lets a later edition be applied early. Nothing is chosen until a person chooses.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/reporting_standard/data/reporting_standard.dart';

class ReportingStandardPage extends StatefulWidget {
  const ReportingStandardPage({super.key, this.service});

  final ReportingStandardService? service;

  @override
  State<ReportingStandardPage> createState() => _ReportingStandardPageState();
}

class _ReportingStandardPageState extends State<ReportingStandardPage> {
  late final ReportingStandardService _service =
      widget.service ?? ReportingStandardService.instance;
  final TextEditingController _ownTitle = TextEditingController();
  final TextEditingController _ownVersion = TextEditingController();

  PreparedUnder? _held;
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {});
  }

  @override
  void dispose() {
    _ownTitle.dispose();
    _ownVersion.dispose();
    super.dispose();
  }

  Future<void> _do(Future<void> Function() act) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await act();
      final held = await _service.read();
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

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    return Scaffold(
      appBar: AppBar(title: Text(context.say('The standard you report under'))),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          if (held != null) ...[
            Text(held.words, key: const Key('prepared-under')),
            for (final one in held.coming)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  context.sayWith(
                    'The {edition} edition applies to years starting on or after {day}.',
                    {'edition': one.edition, 'day': one.appliesFrom},
                  ),
                ),
              ),
            const Divider(height: 32),
            Text(
              context.say('Report under'),
              style: theme.textTheme.titleSmall,
            ),
            for (final standard in held.choices) ...[
              ListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(standard.title),
                subtitle: Text(
                  context.say('The edition of each year, as it applies'),
                ),
                trailing: held.standard == standard.standard
                    ? const Icon(Icons.check)
                    : null,
                onTap: _busy
                    ? null
                    : () => _do(() => _service.choose(standard.standard)),
              ),
              for (final edition in held.coming)
                if (held.standard == standard.standard)
                  TextButton(
                    onPressed: _busy
                        ? null
                        : () => _do(
                            () => _service.choose(
                              standard.standard,
                              edition: edition.edition,
                            ),
                          ),
                    child: Text(
                      context.sayWith('Apply the {edition} edition early', {
                        'edition': edition.edition,
                      }),
                    ),
                  ),
            ],
            const Divider(height: 32),
            Text(
              context.say('Or your own basis'),
              style: theme.textTheme.titleSmall,
            ),
            TextField(
              controller: _ownTitle,
              decoration: InputDecoration(
                labelText: context.say('Its name, such as Our cash basis'),
              ),
            ),
            TextField(
              controller: _ownVersion,
              decoration: InputDecoration(
                labelText: context.say('Its version, such as 1'),
              ),
            ),
            FilledButton(
              onPressed: _busy
                  ? null
                  : () => _do(
                      () => _service.own(
                        _ownTitle.text.trim(),
                        _ownVersion.text.trim(),
                      ),
                    ),
              child: Text(context.say('Report under your own basis')),
            ),
          ],
        ],
      ),
    );
  }
}

/// One line under a report saying what it is prepared under, from the engine. If it cannot be read, the line is left out rather than
/// guessed, and the report itself is unaffected.
class PreparedUnderLine extends StatefulWidget {
  const PreparedUnderLine({super.key, required this.day, this.service});

  /// The report's last day, as 2026-06-30.
  final String day;
  final ReportingStandardService? service;

  @override
  State<PreparedUnderLine> createState() => _PreparedUnderLineState();
}

class _PreparedUnderLineState extends State<PreparedUnderLine> {
  String? _words;

  @override
  void initState() {
    super.initState();
    _read();
  }

  @override
  void didUpdateWidget(PreparedUnderLine old) {
    super.didUpdateWidget(old);
    if (old.day != widget.day || old.service != widget.service) _read();
  }

  Future<void> _read() async {
    try {
      final held = await (widget.service ?? ReportingStandardService.instance)
          .read(day: widget.day);
      if (mounted) setState(() => _words = held.words);
    } catch (_) {
      if (mounted) setState(() => _words = null);
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = _words;
    if (words == null || words.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: 12),
      child: Text(
        words,
        key: const Key('prepared-under-line'),
        style: Theme.of(context).textTheme.bodySmall,
      ),
    );
  }
}
