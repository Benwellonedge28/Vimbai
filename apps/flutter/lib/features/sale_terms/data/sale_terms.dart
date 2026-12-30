// The terms of a sale paid over several months: who buys, what, the price, the instalments and when each falls due.
//
// The engine holds every revision of the terms with the day it governs from and the day it was recorded, and works out each
// instalment so the parts add back to the price exactly. The app only asks and shows. What is due is not what was paid.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// One revision of a sale's terms.
class SaleTerms {
  const SaleTerms({
    required this.number,
    required this.revision,
    required this.from,
    required this.recordedOn,
    required this.customer,
    required this.description,
    required this.price,
    required this.currency,
    required this.instalments,
    required this.everyMonths,
    required this.firstDue,
    required this.governingLaw,
    this.reshape,
  });

  final String number;
  final int revision;

  /// The first day these terms govern.
  final String from;

  /// The day this revision was written down.
  final String recordedOn;
  final String customer;
  final String description;

  /// The price as the engine wrote it, with every decimal place the currency has.
  final String price;
  final String currency;
  final int instalments;
  final int everyMonths;
  final String firstDue;

  /// The name of the place whose law governs the sale, when the parties chose one.
  final String? governingLaw;

  /// How this revision reshaped the instalments not yet due: "catch_up", "spread" or "new_plan"; none for the first.
  final String? reshape;

  factory SaleTerms.fromJson(Map<String, dynamic> json, {String? number}) =>
      SaleTerms(
        number: (number ?? json['number'] ?? '') as String,
        revision: (json['revision'] as num?)?.toInt() ?? 0,
        from: (json['from'] ?? '') as String,
        recordedOn: (json['recorded_on'] ?? '') as String,
        customer: (json['customer'] ?? '') as String,
        description: (json['description'] ?? '') as String,
        price: (json['price'] ?? '') as String,
        currency: (json['currency'] ?? '') as String,
        instalments: (json['instalments'] as num?)?.toInt() ?? 0,
        everyMonths: (json['every_months'] as num?)?.toInt() ?? 0,
        firstDue: (json['first_due'] ?? '') as String,
        governingLaw:
            (json['governing_law'] as Map<String, dynamic>?)?['name']
                as String?,
        reshape: json['reshape'] as String?,
      );
}

/// One instalment: its day, its amount, and whether it is due on the day asked.
class Instalment {
  const Instalment({
    required this.number,
    required this.due,
    required this.amount,
    required this.isDue,
  });

  final int number;
  final String due;
  final String amount;
  final bool isDue;
}

/// One sale on a day, as known on a day: the terms that govern it, the instalments and the revisions recorded by then.
class SaleOnDay {
  const SaleOnDay({
    required this.date,
    required this.terms,
    required this.schedule,
    required this.dueSoFar,
    required this.stillToFallDue,
    required this.revisions,
    required this.note,
  });

  final String date;
  final SaleTerms? terms;
  final List<Instalment> schedule;
  final String? dueSoFar;
  final String? stillToFallDue;
  final List<SaleTerms> revisions;
  final String note;

  factory SaleOnDay.fromJson(Map<String, dynamic> json) {
    final number = json['number'] as String?;
    final terms = json['terms'];
    return SaleOnDay(
      date: (json['date'] ?? '') as String,
      terms: terms is Map<String, dynamic>
          ? SaleTerms.fromJson(terms, number: number)
          : null,
      schedule: [
        for (final one in json['schedule'] as List? ?? const [])
          Instalment(
            number: ((one as Map<String, dynamic>)['number'] as num).toInt(),
            due: one['due'] as String,
            amount: one['amount'] as String,
            isDue: one['state'] == 'due',
          ),
      ],
      dueSoFar: json['due_so_far'] as String?,
      stillToFallDue: json['still_to_fall_due'] as String?,
      revisions: [
        for (final one in json['revisions'] as List? ?? const [])
          SaleTerms.fromJson(one as Map<String, dynamic>, number: number),
      ],
      note: (json['note'] ?? '') as String,
    );
  }
}

class SaleTermsService {
  SaleTermsService({http.Client? client}) : _client = client ?? http.Client();

  final http.Client _client;

  static final SaleTermsService instance = SaleTermsService();

  static const String _address = '${AppConfig.accountingRoute}/sale-terms';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  /// Every sale, with the terms recorded last.
  Future<List<SaleTerms>> all() async {
    final body = _answer(
      await _client.get(Uri.parse(_address), headers: _headers),
    );
    return [
      for (final one in body['sales'] as List? ?? const [])
        SaleTerms.fromJson(one as Map<String, dynamic>),
    ];
  }

  /// One sale on [day], as known on [knownOn]; today for either left out.
  Future<SaleOnDay> one(String number, {String? day, String? knownOn}) async =>
      SaleOnDay.fromJson(
        _answer(
          await _client.get(
            Uri.parse(_address).replace(
              queryParameters: {
                'number': number,
                if (day != null) 'date': day,
                if (knownOn != null) 'known_on': knownOn,
              },
            ),
            headers: _headers,
          ),
        ),
      );

  /// The terms of a sale, or a revision of them from [from]. Fields left empty in a revision keep the earlier terms.
  Future<SaleOnDay> state(Map<String, String> fields) async =>
      SaleOnDay.fromJson(
        _answer(
          await _client.post(
            Uri.parse(_address),
            headers: _headers,
            body: jsonEncode({
              for (final entry in fields.entries)
                if (entry.value.trim().isNotEmpty)
                  entry.key: entry.value.trim(),
            }),
          ),
        ),
      );

  Map<String, dynamic> _answer(http.Response answer) {
    final body = answer.body.isEmpty ? null : jsonDecode(answer.body);
    if (answer.statusCode == 200 && body is Map<String, dynamic>) return body;
    if (answer.statusCode == 404) throw Exception('No sale has that number.');
    if (body is Map<String, dynamic>) {
      for (final key in ['detail', 'message', 'error']) {
        final words = body[key];
        if (words is String && words.trim().isNotEmpty) throw Exception(words);
      }
    }
    throw Exception('The engine refused this: ${answer.statusCode}.');
  }
}
