// The page where a person chooses the language the app is shown in.
import 'package:flutter/material.dart';
import 'package:vimbai_mobile_client/core/locale/held_locales.g.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class LanguagePage extends StatelessWidget {
  const LanguagePage({super.key});

  @override
  Widget build(BuildContext context) {
    final language = LanguageScope.maybeOf(context);
    final chosen = language?.symbols.tag;
    final sample = context.amount('1234567.5', 'USD');
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Language'))),
      body: ListView(
        children: [
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(
              context.say(
                'The language the app is shown in. Amounts are written the way it writes them, with every digit.',
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Text(sample, key: const Key('sample-amount')),
          ),
          for (final one in heldLocales)
            ListTile(
              title: Text(one.ownName),
              subtitle: Text(one.tag),
              trailing: one.tag == chosen ? const Icon(Icons.check) : null,
              onTap: language == null ? null : () => language.choose(one),
            ),
        ],
      ),
    );
  }
}
