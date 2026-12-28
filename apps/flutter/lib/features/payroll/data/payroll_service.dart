// A month's pay runs: worked out, looked at again, approved, cancelled and put into the books.
//
// The arithmetic is the engine's. This service sends what somebody stated about each person's pay and brings back the
// payslips and totals, so a figure on the screen is the figure the books will hold. No rate is written here: tax and
// contributions are whatever the person running the payroll entered, and nothing is taken off that nobody entered.
//
// A run is kept by the engine from the moment it is worked out. Closing the app does not lose it.
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// What a line does to somebody's pay, and for a deduction who the money is held for.
enum PayItemKind {
  earning('earning', '', 'Added to pay'),
  incomeTax('deduction', 'income_tax', 'Taken off: income tax'),
  socialSecurity('deduction', 'social_security', 'Taken off: social security'),
  pension('deduction', 'pension', 'Taken off: pension'),
  medicalAid('deduction', 'medical_aid', 'Taken off: medical aid'),
  other('deduction', 'other', 'Taken off: something else'),
  employer('employer', '', 'Paid by the business on top');

  const PayItemKind(this.effect, this.heldFor, this.label);

  final String effect;
  final String heldFor;
  final String label;

  static PayItemKind of(Object? effect, Object? heldFor) => values.firstWhere(
    (kind) => kind.effect == effect && kind.heldFor == (heldFor ?? ''),
    orElse: () => throw FormatException('Not a pay line: $effect, $heldFor'),
  );
}

/// One line of pay as somebody stated it: an amount, or a percentage of gross pay.
class PayItem {
  final String name;
  final PayItemKind kind;
  final ExactAmount? amount;
  final ExactAmount? percent;

  /// The most pay the percentage is taken of, when there is a ceiling.
  final ExactAmount? upTo;

  const PayItem({
    required this.name,
    required this.kind,
    this.amount,
    this.percent,
    this.upTo,
  });

  factory PayItem.fromJson(Map<String, dynamic> json) => PayItem(
    name: (json['name'] as String?) ?? '',
    kind: PayItemKind.of(json['effect'], json['held_for']),
    amount: exactAmountFromJsonNullable(json['amount']),
    percent: exactAmountFromJsonNullable(json['percent']),
    upTo: exactAmountFromJsonNullable(json['up_to']),
  );

  Map<String, dynamic> toJson() => {
    'name': name,
    'effect': kind.effect,
    if (kind.heldFor.isNotEmpty) 'held_for': kind.heldFor,
    if (amount != null) 'amount': amount!.toDecimalString(),
    if (percent != null) 'percent': percent!.toDecimalString(),
    if (upTo != null) 'up_to': upTo!.toDecimalString(),
  };
}

/// One person on a run, as stated.
class PayrollPerson {
  final String name;

  /// Who this is on the staff list, when the run came with one. Two people of one name are told apart by it.
  final String personId;
  final List<PayItem> items;

  const PayrollPerson({
    required this.name,
    this.personId = '',
    required this.items,
  });

  factory PayrollPerson.fromJson(Map<String, dynamic> json) => PayrollPerson(
    name: (json['name'] as String?) ?? '',
    personId: (json['person_id'] as String?) ?? '',
    items: _items(json['items']),
  );

  Map<String, dynamic> toJson() => {
    'name': name,
    if (personId.isNotEmpty) 'person_id': personId,
    'items': [for (final item in items) item.toJson()],
  };
}

List<PayItem> _items(Object? rows) => [
  for (final row in (rows as List?) ?? const [])
    PayItem.fromJson(row as Map<String, dynamic>),
];

/// What one person takes home, and every line that got there.
class Payslip {
  final String name;
  final List<PayItem> lines;
  final ExactAmount gross;
  final ExactAmount withheld;
  final ExactAmount net;
  final ExactAmount employer;

  const Payslip({
    required this.name,
    required this.lines,
    required this.gross,
    required this.withheld,
    required this.net,
    required this.employer,
  });

  factory Payslip.fromJson(Map<String, dynamic> json) => Payslip(
    name: (json['name'] as String?) ?? '',
    lines: _items(json['lines']),
    gross: ExactAmount.fromJson(json['gross']),
    withheld: ExactAmount.fromJson(json['withheld']),
    net: ExactAmount.fromJson(json['net']),
    employer: ExactAmount.fromJson(json['employer']),
  );
}

/// A pay run, as the engine holds it. In a list it comes with totals only: [payslips] and what was stated are empty.
class PayrollRun {
  final String id;
  final String period;
  final String reference;

  /// `regular`, or `supplementary` for an extra payment in a month somebody was already paid for.
  final String runType;

  /// `draft`, `approved`, `posting`, `posted` or `cancelled`.
  final String status;

  /// The version of the figures on the screen. The engine refuses to move a run that has changed since.
  final String revision;
  final String currency;
  final int people;
  final ExactAmount gross;
  final ExactAmount withheld;
  final Map<PayItemKind, ExactAmount> heldFor;
  final ExactAmount net;
  final ExactAmount employer;
  final ExactAmount cost;
  final List<Payslip> payslips;
  final List<PayItem> statedForEveryone;
  final List<PayrollPerson> statedPeople;

  const PayrollRun({
    required this.id,
    required this.period,
    required this.reference,
    required this.runType,
    required this.status,
    required this.revision,
    required this.currency,
    required this.people,
    required this.gross,
    required this.withheld,
    required this.heldFor,
    required this.net,
    required this.employer,
    required this.cost,
    required this.payslips,
    required this.statedForEveryone,
    required this.statedPeople,
  });

  bool get isPosted => status == 'posted';

  /// Whether the figures can still be changed.
  bool get isOpen => status == 'draft' || status == 'approved';

  /// Whether the totals agree with each other and with the payslips. They always should; a run that does not is not
  /// offered for posting.
  bool get addsUp =>
      gross - withheld == net &&
      gross + employer == cost &&
      ExactAmount.sum(heldFor.values) == withheld &&
      ExactAmount.sum(payslips.map((slip) => slip.net)) == net &&
      ExactAmount.sum(payslips.map((slip) => slip.gross)) == gross;

  factory PayrollRun.fromJson(Map<String, dynamic> json) {
    final totals = (json['totals'] as Map<String, dynamic>?) ?? const {};
    final held = (totals['held_for'] as Map<String, dynamic>?) ?? const {};
    final stated = (json['stated'] as Map<String, dynamic>?) ?? const {};
    String text(String key) => (json[key] as String?) ?? '';
    return PayrollRun(
      id: text('id'),
      period: text('period'),
      reference: text('reference'),
      runType: text('run_type'),
      status: text('status'),
      revision: text('revision'),
      currency: text('currency'),
      people: (json['people_count'] as num?)?.toInt() ?? 0,
      gross: ExactAmount.fromJson(totals['gross']),
      withheld: ExactAmount.fromJson(totals['withheld']),
      heldFor: {
        for (final entry in held.entries)
          PayItemKind.of('deduction', entry.key): ExactAmount.fromJson(
            entry.value,
          ),
      },
      net: ExactAmount.fromJson(totals['net']),
      employer: ExactAmount.fromJson(totals['employer']),
      cost: ExactAmount.fromJson(totals['cost']),
      payslips: [
        for (final person in (json['people'] as List?) ?? const [])
          Payslip.fromJson(person as Map<String, dynamic>),
      ],
      statedForEveryone: _items(stated['for_everyone']),
      statedPeople: [
        for (final person in (stated['people'] as List?) ?? const [])
          PayrollPerson.fromJson(person as Map<String, dynamic>),
      ],
    );
  }
}

/// A month's wages, as the engine's payroll journal posted it.
///
/// The figures are the engine's own: the net owed and the total cost are worked out where the entry is posted, from the
/// run's stated amounts, so what the screen shows after posting is what the books now say rather than a second sum.
class PostedPayroll {
  const PostedPayroll({
    required this.period,
    required this.reference,
    required this.grossWages,
    required this.withheld,
    required this.employerContributions,
    required this.netPay,
    required this.totalCost,
    required this.wagesAccount,
    required this.deductionsAccount,
    required this.netAccount,
    required this.journalEntryId,
    required this.entryDate,
  });

  final String period;
  final String reference;
  final String grossWages;

  /// Everything withheld from the payslips, added up by the engine.
  final String withheld;
  final String employerContributions;

  /// What the staff are still owed.
  final String netPay;

  /// What the month cost the business: the gross plus the employer's own contribution.
  final String totalCost;
  final String wagesAccount;
  final String deductionsAccount;
  final String netAccount;
  final String journalEntryId;

  /// The last day of the month the entry is dated in.
  final String entryDate;

  factory PostedPayroll.fromJson(Map<String, dynamic> json) => PostedPayroll(
    period: (json['period'] as String?) ?? '',
    reference: (json['reference_number'] as String?) ?? '',
    grossWages: (json['gross_wages'] as String?) ?? '',
    withheld: (json['withheld'] as String?) ?? '',
    employerContributions: (json['employer_contributions'] as String?) ?? '',
    netPay: (json['net_pay'] as String?) ?? '',
    totalCost: (json['total_cost'] as String?) ?? '',
    wagesAccount: (json['wages_account'] as String?) ?? '',
    deductionsAccount: (json['deductions_account'] as String?) ?? '',
    netAccount: (json['net_account'] as String?) ?? '',
    journalEntryId: (json['journal_entry_id'] as String?) ?? '',
    entryDate: (json['entry_date'] as String?) ?? '',
  );
}

/// The payroll door of one Book.
class PayrollService {
  PayrollService._();

  static final PayrollService instance = PayrollService._();

  /// A second instance for a test that needs a transport of its own.
  PayrollService.fresh();

  static const String _base = AppConfig.apiUrl;

  http.Client _client = http.Client();

  /// A test calls the service against a transport it controls. Nothing in the app sets this.
  @visibleForTesting
  void useClient(http.Client client) => _client = client;

  String? _token;

  /// A test may act as a particular session; the app leaves this alone so the session's own token is used.
  @visibleForTesting
  void setAuthToken(String token) => _token = token;

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(_token) != null)
      'Authorization': 'Bearer ${SessionToken.or(_token)}',
    ...BookContext.instance.headers(),
  };

  /// The runs of a month, by reference, with totals and nobody's pay.
  Future<List<PayrollRun>> runs(String period) async {
    final rows = await _ask(
      'GET',
      '/accounting/pay-runs?period=${_query(period)}',
    );
    return [
      for (final row in rows as List)
        PayrollRun.fromJson(row as Map<String, dynamic>),
    ];
  }

  /// One run, with its payslips and what was stated for it.
  Future<PayrollRun> open(String id) =>
      _run('GET', '/accounting/pay-runs/${_query(id)}');

  /// Work a new run out and keep it. The same request sent twice answers with the first run.
  Future<PayrollRun> workOut({
    required String period,
    required String reference,
    required List<PayItem> forEveryone,
    required List<PayrollPerson> people,
    bool extraPayment = false,
  }) => _run('POST', '/accounting/pay-runs', {
    'period': period.trim(),
    'reference': reference,
    'run_type': extraPayment ? 'supplementary' : 'regular',
    ..._stated(forEveryone, people),
  });

  /// State [run] again and work it out again. An approved run has to be approved again.
  Future<PayrollRun> change(
    PayrollRun run, {
    required List<PayItem> forEveryone,
    required List<PayrollPerson> people,
  }) => _run('PUT', '/accounting/pay-runs/${_query(run.id)}', {
    'revision': run.revision,
    ..._stated(forEveryone, people),
  });

  /// Approve exactly the figures in [run].
  Future<PayrollRun> approve(PayrollRun run) => _run(
    'POST',
    '/accounting/pay-runs/${_query(run.id)}/approve',
    {'revision': run.revision},
  );

  /// Give up a run nobody will be paid from. The engine keeps it, marked as cancelled.
  Future<PayrollRun> cancel(PayrollRun run) => _run(
    'POST',
    '/accounting/pay-runs/${_query(run.id)}/cancel',
    {'revision': run.revision},
  );

  /// Put an approved run into the books. Asking again answers with the same entry, never a second one.
  Future<PayrollRun> post(PayrollRun run) =>
      _run('POST', '/accounting/pay-runs/${_query(run.id)}/post', const {});

  /// What the books recorded for a posted run: the entry's date and the accounts the Book's own chart gave it.
  Future<PostedPayroll?> inTheBooks(PayrollRun run) async {
    final rows = await _ask(
      'GET',
      '/accounting/payroll?period=${_query(run.period)}',
    );
    for (final row in rows as List) {
      final posted = PostedPayroll.fromJson(row as Map<String, dynamic>);
      if (posted.reference == run.reference) return posted;
    }
    return null;
  }

  static String _query(String text) => Uri.encodeComponent(text.trim());

  static Map<String, dynamic> _stated(
    List<PayItem> forEveryone,
    List<PayrollPerson> people,
  ) => {
    'for_everyone': [for (final item in forEveryone) item.toJson()],
    'people': [for (final person in people) person.toJson()],
  };

  Future<PayrollRun> _run(
    String method,
    String path, [
    Map<String, dynamic>? body,
  ]) async => PayrollRun.fromJson(
    await _ask(method, path, body) as Map<String, dynamic>,
  );

  Future<Object?> _ask(
    String method,
    String path, [
    Map<String, dynamic>? body,
  ]) async {
    final request = http.Request(method, Uri.parse('$_base$path'))
      ..headers.addAll(_headers);
    if (body != null) request.body = jsonEncode(body);
    final answer = await http.Response.fromStream(await _client.send(request));
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_refusalOf(answer));
    }
    return jsonDecode(utf8.decode(answer.bodyBytes));
  }

  /// The engine's own sentence when it refuses, rather than a status code and a wall of JSON.
  String _refusalOf(http.Response answer) {
    try {
      final body = jsonDecode(answer.body);
      if (body is Map<String, dynamic>) {
        for (final key in ['detail', 'message', 'error']) {
          final words = body[key];
          if (words is String && words.trim().isNotEmpty) return words;
        }
      }
    } catch (_) {
      // the body was not the engine's envelope, so the status is all there is to say
    }
    return 'The engine answered ${answer.statusCode}.';
  }
}
