// The accounting standard a Book reports under, and the edition a report on a day is prepared under.
//
// The engine holds the standards by reference and decides which edition applies to the Book's financial year; the app only asks and
// shows. A Book that said nothing names no standard, and nothing is chosen for it.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One edition the register holds, to choose from.
class EditionChoice {
  const EditionChoice({required this.edition, required this.appliesFrom});

  final String edition;
  final String appliesFrom;
}

/// One standard the register holds, to choose from.
class StandardChoice {
  const StandardChoice({
    required this.standard,
    required this.title,
    required this.editions,
  });

  final String standard;
  final String title;
  final List<EditionChoice> editions;
}

/// What a report on a day is prepared under.
class PreparedUnder {
  const PreparedUnder({
    required this.stated,
    required this.words,
    required this.standard,
    required this.edition,
    required this.coming,
    required this.choices,
  });

  /// False when the Book has not said which standard it reports under.
  final bool stated;

  /// The engine's own sentence, such as "Prepared under the IFRS for SMEs Accounting Standard (2015 edition), …", or its note.
  final String words;
  final String? standard;
  final String? edition;

  /// Later editions already issued that do not apply yet, with the day each starts.
  final List<EditionChoice> coming;
  final List<StandardChoice> choices;

  factory PreparedUnder.fromJson(Map<String, dynamic> json) => PreparedUnder(
    stated: json['stated'] == true,
    words: (json['words'] ?? json['note'] ?? '') as String,
    standard: json['standard'] as String?,
    edition: json['edition'] as String?,
    coming: [
      for (final one in json['coming'] as List? ?? const [])
        EditionChoice(
          edition: (one as Map<String, dynamic>)['edition'] as String,
          appliesFrom: one['applies_from'] as String,
        ),
    ],
    choices: [
      for (final one in json['standards'] as List? ?? const [])
        StandardChoice(
          standard: (one as Map<String, dynamic>)['standard'] as String,
          title: one['title'] as String,
          editions: [
            for (final edition in one['editions'] as List? ?? const [])
              EditionChoice(
                edition: (edition as Map<String, dynamic>)['edition'] as String,
                appliesFrom: edition['applies_from'] as String,
              ),
          ],
        ),
    ],
  );
}

class ReportingStandardService {
  ReportingStandardService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final ReportingStandardService instance = ReportingStandardService();

  static const String _address =
      '${AppConfig.accountingRoute}/reporting-standard';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  /// What a report on this day is prepared under; today's when no day is given.
  Future<PreparedUnder> read({String? day}) async => PreparedUnder.fromJson(
    _answer(
      await _client.get(
        Uri.parse(day == null ? _address : '$_address?date=$day'),
        headers: _headers,
      ),
    ),
  );

  /// From today the Book reports under this standard; with [edition], a later edition applied early.
  Future<void> choose(String standard, {String? edition}) async => _answer(
    await _client.post(
      Uri.parse(_address),
      headers: _headers,
      body: jsonEncode({
        'standard': standard,
        if (edition != null) 'edition': edition,
      }),
    ),
  );

  /// From today the Book reports under its own basis, described in its own words.
  Future<void> own(String title, String version) async => _answer(
    await _client.post(
      Uri.parse(_address),
      headers: _headers,
      body: jsonEncode({'own_title': title, 'own_edition': version}),
    ),
  );

  Map<String, dynamic> _answer(http.Response answer) {
    final body = answer.body.isEmpty ? null : jsonDecode(answer.body);
    if (answer.statusCode == 200 && body is Map<String, dynamic>) return body;
    if (body is Map<String, dynamic>) {
      for (final key in ['detail', 'message', 'error']) {
        final words = body[key];
        if (words is String && words.trim().isNotEmpty) throw Exception(words);
      }
    }
    throw Exception('The engine refused this: ${answer.statusCode}.');
  }
}
