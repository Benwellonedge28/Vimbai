// Entries that come back by themselves, such as the rent of every month.
//
// The engine knows the days, posts each entry once, and says what waits and why. The app only asks and shows.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One time an entry comes back.
class ComesBack {
  const ComesBack({required this.date, required this.postsOn, this.why = ''});

  /// Its own day. This one is sent back to leave it out.
  final String date;

  /// The day it is posted on, which is another one when its own is a day of rest.
  final DateTime postsOn;

  /// Why it could not be posted.
  final String why;

  factory ComesBack.fromJson(Map<String, dynamic> json) => ComesBack(
    date: json['date'] as String,
    postsOn: DateTime.parse(json['posts_on'] as String),
    why: json['why'] as String? ?? '',
  );
}

class RepeatingLine {
  const RepeatingLine({
    required this.account,
    required this.debit,
    required this.credit,
  });

  final String account;
  final ExactAmount debit;
  final ExactAmount credit;

  factory RepeatingLine.fromJson(Map<String, dynamic> json) => RepeatingLine(
    account: json['account_number'] as String,
    debit: exactAmountFromJson(json['debit']),
    credit: exactAmountFromJson(json['credit']),
  );
}

class RepeatingEntry {
  const RepeatingEntry({
    required this.id,
    required this.description,
    required this.unit,
    required this.every,
    required this.lines,
    required this.posted,
    required this.stopped,
    required this.waiting,
    this.next,
  });

  final String id;
  final String description;
  final String unit;
  final int every;
  final List<RepeatingLine> lines;

  /// How many are in the journal.
  final int posted;
  final bool stopped;
  final List<ComesBack> waiting;
  final ComesBack? next;

  ExactAmount get amount => ExactAmount.sum(lines.map((line) => line.debit));

  String get howOften => every == 1 ? 'every $unit' : 'every $every ${unit}s';

  factory RepeatingEntry.fromJson(Map<String, dynamic> json) => RepeatingEntry(
    id: json['id'] as String,
    description: json['description'] as String,
    unit: json['unit'] as String,
    every: json['every'] as int,
    lines: [
      for (final line in json['lines'] as List)
        RepeatingLine.fromJson(line as Map<String, dynamic>),
    ],
    posted: json['posted'] as int,
    stopped: (json['stopped_at'] as String? ?? '').isNotEmpty,
    waiting: [
      for (final one in json['waiting'] as List)
        ComesBack.fromJson(one as Map<String, dynamic>),
    ],
    next: json['next'] == null
        ? null
        : ComesBack.fromJson(json['next'] as Map<String, dynamic>),
  );
}

/// What posting did.
class PostedNow {
  const PostedNow({
    required this.posted,
    required this.waiting,
    required this.more,
  });

  final int posted;

  /// What could not be posted, each in words with its reason.
  final List<String> waiting;

  /// True when there was more than is posted at once.
  final bool more;

  factory PostedNow.fromJson(Map<String, dynamic> json) => PostedNow(
    posted: (json['posted'] as List).length,
    waiting: [
      for (final one in json['waiting'] as List)
        '${(one as Map)['description']} of ${one['date']}: ${one['why']}',
    ],
    more: json['more'] == true,
  );
}

class RepeatingEntriesService {
  RepeatingEntriesService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final RepeatingEntriesService instance = RepeatingEntriesService();

  static const String _address =
      '${AppConfig.accountingRoute}/repeating-entries';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  Future<List<RepeatingEntry>> read() async {
    final answer = _answer(
      await _client.get(Uri.parse(_address), headers: _headers),
    );
    return [
      for (final one in answer['entries'] as List)
        RepeatingEntry.fromJson(one as Map<String, dynamic>),
    ];
  }

  /// [entry] is what the engine is told: a description, two or more lines, and when it comes back.
  Future<void> keep(Map<String, dynamic> entry) async => _answer(
    await _client.post(
      Uri.parse(_address),
      headers: _headers,
      body: jsonEncode(entry),
    ),
  );

  Future<PostedNow> postWhatIsDue() async => PostedNow.fromJson(
    _answer(await _client.post(Uri.parse('$_address/post'), headers: _headers)),
  );

  Future<void> leaveOut(String id, String date) async => _answer(
    await _client.post(
      Uri.parse('$_address/${Uri.encodeComponent(id)}/skip'),
      headers: _headers,
      body: jsonEncode({'date': date}),
    ),
  );

  Future<void> stop(String id) async => _answer(
    await _client.post(
      Uri.parse('$_address/${Uri.encodeComponent(id)}/stop'),
      headers: _headers,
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
