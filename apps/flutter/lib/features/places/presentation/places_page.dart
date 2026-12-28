// The countries a business is in.
//
// The business says why it names each place: where it is registered, where it works, where its records are kept. Nothing is chosen
// before a person chooses it, and a business that said nothing is in no country.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/places/data/places.dart';

class PlacesPage extends StatefulWidget {
  const PlacesPage({super.key, this.service});

  final PlacesService? service;

  @override
  State<PlacesPage> createState() => _PlacesPageState();
}

class _PlacesPageState extends State<PlacesPage> {
  late final PlacesService _service = widget.service ?? PlacesService.instance;
  final TextEditingController _search = TextEditingController();

  PlacesOnDay? _held;
  PlaceList _list = const PlaceList(places: [], reasons: []);
  String? _reason;
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {
      _list = await _service.all();
    });
  }

  @override
  void dispose() {
    _search.dispose();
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

  List<PlaceChoice> get _shown {
    final words = _search.text.trim().toLowerCase();
    if (words.isEmpty) return const [];
    return [
      for (final one in _list.places)
        if (one.name.toLowerCase().contains(words) ||
            one.code.toLowerCase() == words)
          one,
    ];
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    final shown = _shown;
    final reason = _reason;
    return Scaffold(
      appBar: AppBar(title: const Text('Countries you are in')),
      body: CustomScrollView(
        slivers: [
          SliverPadding(
            padding: const EdgeInsets.all(16),
            sliver: SliverList.list(
              children: [
                const Text(
                  'Say where your business is registered, where it works and where its records are kept.',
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
                if (held != null && held.places.isEmpty)
                  const Text('You have not said where your business is yet.'),
                if (held != null)
                  for (final one in held.places)
                    ListTile(
                      contentPadding: EdgeInsets.zero,
                      title: Text(one.name),
                      subtitle: Text(
                        one.cameAfter.isEmpty
                            ? reasonWords(one.reason)
                            : '${reasonWords(one.reason)}. Before it: ${one.cameAfter.join(', ')}',
                      ),
                      trailing: one.id == null
                          ? null
                          : IconButton(
                              tooltip: 'Remove ${one.name}',
                              icon: const Icon(Icons.close),
                              onPressed: _busy
                                  ? null
                                  : () => _do(() => _service.remove(one.id!)),
                            ),
                    ),
                if (held != null && held.taxesInForce.isNotEmpty) ...[
                  const SizedBox(height: 8),
                  Text(
                    'Your taxes today: ${held.taxesInForce.join(', ')}',
                  ),
                ],
                const Divider(height: 32),
                Text('Add a country', style: theme.textTheme.titleSmall),
                DropdownButton<String>(
                  isExpanded: true,
                  hint: const Text('Why you name it'),
                  value: reason,
                  items: [
                    for (final one in _list.reasons)
                      DropdownMenuItem(
                        value: one,
                        child: Text(reasonWords(one)),
                      ),
                  ],
                  onChanged: _busy
                      ? null
                      : (chosen) => setState(() => _reason = chosen),
                ),
                TextField(
                  controller: _search,
                  decoration: const InputDecoration(
                    labelText: 'Find a country',
                    helperText: 'Such as Zimbabwe, or its two letters ZW',
                    prefixIcon: Icon(Icons.search),
                  ),
                  onChanged: (_) => setState(() {}),
                ),
                if (_search.text.trim().isNotEmpty && shown.isEmpty)
                  const Text('None found.'),
              ],
            ),
          ),
          SliverList.builder(
            itemCount: shown.length,
            itemBuilder: (context, at) {
              final one = shown[at];
              return ListTile(
                title: Text(one.name),
                subtitle: Text(one.code),
                onTap: _busy || reason == null
                    ? null
                    : () => _do(() => _service.name(reason, one.code)),
              );
            },
          ),
        ],
      ),
    );
  }
}
