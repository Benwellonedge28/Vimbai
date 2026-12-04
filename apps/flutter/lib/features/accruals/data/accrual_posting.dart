// The period-end journals, as the phone sees them: a cost used but not billed, and money paid for something not yet used.
//
// A month's profit is only true if the month carries what it really used. Two ordinary cases spoil that, and neither is a
// mistake anybody made:
//
// * the electricity for November is billed in December, so November looks better than it was and December carries a cost it
//   did not cause. November takes the cost on an estimate and owes it, and the estimate is taken back when the bill is
//   posted;
// * a year of insurance is paid in one go in January, but eleven twelfths of it buys something not yet used. It is an asset
//   that is spent down a month at a time, not January's cost.
//
// What the engine decides, and this only carries: the figures, the months and the reversal. Nothing here works out a
// share, and nothing here dates an entry on the day somebody pressed the button.
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// A cost charged to a month it has not been billed for.
class Accrual {
  const Accrual({
    required this.id,
    required this.period,
    required this.expenseAccount,
    required this.accruedAccount,
    required this.amount,
    required this.description,
    required this.journalEntryId,
    required this.reversalEntryId,
    required this.reversedOn,
  });

  final String id;

  /// The month it belongs to, as `2026-11`.
  final String period;
  final String expenseAccount;
  final String accruedAccount;

  /// What the month was charged, as the engine carried it.
  final String amount;
  final String description;
  final String journalEntryId;

  /// The reversing entry, when the estimate has been taken back.
  final String reversalEntryId;

  /// The day the reversal was dated, which is the start of the month after the one it belongs to.
  final String reversedOn;

  /// Still standing means the cost is still on the month and the liability still owed: nothing has taken it back.
  bool get isStanding => reversalEntryId.trim().isEmpty;

  factory Accrual.fromJson(Map<String, dynamic> json) => Accrual(
    id: (json['id'] as String?) ?? '',
    period: (json['period'] as String?) ?? '',
    expenseAccount: (json['expense_account'] as String?) ?? '',
    accruedAccount: (json['accrued_account'] as String?) ?? '',
    amount: (json['amount'] as String?) ?? '',
    description: (json['description'] as String?) ?? '',
    journalEntryId: (json['journal_entry_id'] as String?) ?? '',
    reversalEntryId: (json['reversal_entry_id'] as String?) ?? '',
    reversedOn: (json['reversed_on'] as String?) ?? '',
  );
}

/// One month of a prepayment, as the engine split it.
class MonthShare {
  const MonthShare({
    required this.period,
    required this.amount,
    this.hasReleaseJournal = false,
  });

  final String period;
  final String amount;
  final bool hasReleaseJournal;

  factory MonthShare.fromJson(Map<String, dynamic> json) => MonthShare(
    period: (json['period'] as String?) ?? '',
    amount: (json['amount'] as String?) ?? '',
    hasReleaseJournal: json['has_release_journal'] == true,
  );
}

enum ReleaseVerification { verified, verifiedLegacy, needsReview }

/// The engine's evidence for one prepayment release.
class PrepaymentRelease {
  const PrepaymentRelease._({
    required this.period,
    required this.verification,
    required this.journalEntryId,
    required this.entryDate,
    required this.amount,
  });

  final String period;
  final ReleaseVerification verification;
  final String journalEntryId;
  final String entryDate;
  final String amount;

  factory PrepaymentRelease.fromJson(Map<String, dynamic> json) {
    String field(String name) => switch (json[name]) {
      String value => value.trim(),
      _ => '',
    };
    final journal = field('journal_entry_id');
    final date = field('entry_date');
    final amount = field('amount');
    final verification = switch (json['verification']) {
      'verified'
          when journal.isNotEmpty && date.isNotEmpty && amount.isNotEmpty =>
        ReleaseVerification.verified,
      'verified_legacy'
          when journal.isNotEmpty && date.isNotEmpty && amount.isNotEmpty =>
        ReleaseVerification.verifiedLegacy,
      _ => ReleaseVerification.needsReview,
    };
    return PrepaymentRelease._(
      period: field('period'),
      verification: verification,
      journalEntryId: journal,
      entryDate: date,
      amount: amount,
    );
  }
}

/// Money already paid for something the business has not used yet.
class Prepayment {
  const Prepayment({
    required this.id,
    required this.reference,
    required this.description,
    required this.total,
    required this.months,
    required this.coversFrom,
    required this.prepaidAccount,
    required this.expenseAccount,
    required this.stillToUse,
    required this.schedule,
    required this.released,
    this.releaseReceipts = const [],
    this.creationNeedsReview = false,
  });

  final String id;
  final String reference;
  final String description;

  /// What was paid, in the Book's own money.
  final String total;
  final int months;
  final String coversFrom;
  final String prepaidAccount;
  final String expenseAccount;

  /// What is still to be used, as the engine states it.
  final String stillToUse;

  /// What each month costs, exactly, so the parts add back to what was paid.
  final List<MonthShare> schedule;

  /// Released and reserved months reported by the engine.
  final List<String> released;
  final List<PrepaymentRelease> releaseReceipts;
  final bool creationNeedsReview;

  bool get hasReleaseReview => releaseReceipts.any(
    (receipt) => receipt.verification == ReleaseVerification.needsReview,
  );

  /// The month to release next: the earliest one not yet used up.
  String get nextMonth {
    final reserved = {
      ...released,
      for (final receipt in releaseReceipts) receipt.period,
    };
    for (final share in schedule) {
      if (!reserved.contains(share.period)) return share.period;
    }
    return '';
  }

  /// What that month will move, so the person sees the figure before it is posted.
  String get nextAmount {
    final month = nextMonth;
    if (month.isEmpty) return '';
    for (final share in schedule) {
      if (share.period == month) return share.amount;
    }
    return '';
  }

  bool get isUsedUp => nextMonth.isEmpty;

  factory Prepayment.fromJson(Map<String, dynamic> json) => Prepayment(
    id: (json['id'] as String?) ?? '',
    reference: (json['reference_number'] as String?) ?? '',
    description: (json['description'] as String?) ?? '',
    total: (json['total_amount'] as String?) ?? '',
    months: int.tryParse('${json['months'] ?? ''}') ?? 0,
    coversFrom: (json['covers_from'] as String?) ?? '',
    prepaidAccount: (json['prepaid_account'] as String?) ?? '',
    expenseAccount: (json['expense_account'] as String?) ?? '',
    stillToUse: (json['still_to_use'] as String?) ?? '',
    schedule: ((json['schedule'] as List?) ?? const [])
        .whereType<Map<String, dynamic>>()
        .map(MonthShare.fromJson)
        .toList(),
    released: ((json['released'] as List?) ?? const [])
        .whereType<String>()
        .toList(),
    creationNeedsReview: switch (json['creation_evidence']) {
      {'verification': 'needs_review'} => true,
      _ => false,
    },
    releaseReceipts: ((json['release_receipts'] as List?) ?? const [])
        .whereType<Map<String, dynamic>>()
        .map(PrepaymentRelease.fromJson)
        .where((receipt) => receipt.period.isNotEmpty)
        .toList(),
  );
}

/// A posted prepayment journal to review before reconstructing its register row.
class UnregisteredPrepayment {
  const UnregisteredPrepayment({
    required this.reference,
    required this.journalId,
    required this.date,
    required this.amount,
    required this.reason,
    required this.cashCandidateId,
    this.cashEntryId = '',
  });

  final String reference;
  final String journalId;
  final String date;
  final String amount;
  final String reason;
  final String cashCandidateId;
  final String cashEntryId;

  factory UnregisteredPrepayment.fromJson(Map<String, dynamic> json) =>
      UnregisteredPrepayment(
        reference: (json['reference_number'] as String?) ?? '',
        journalId: (json['journal_entry_id'] as String?) ?? '',
        date: (json['entry_date'] as String?) ?? '',
        amount: (json['amount'] as String?) ?? '',
        reason: (json['reason'] as String?) ?? '',
        cashCandidateId: (json['cash_candidate_id'] as String?) ?? '',
        cashEntryId: (json['cash_entry_id'] as String?) ?? '',
      );
}

class PrepaymentRegisterPreview {
  const PrepaymentRegisterPreview({
    required this.total,
    required this.schedule,
    this.restoreToken = '',
  });

  final String total;
  final List<MonthShare> schedule;
  final String restoreToken;

  bool get canRestore =>
      restoreToken.isNotEmpty &&
      schedule.isNotEmpty &&
      !schedule.any((share) => share.hasReleaseJournal);
}

/// Talking to the engine's accruals and prepayments journals.
class AccrualPostingService {
  AccrualPostingService._();

  static final AccrualPostingService instance = AccrualPostingService._();

  /// A second instance for a test that needs a transport of its own.
  AccrualPostingService.fresh();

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

  Future<List<Accrual>> accruals({String period = ''}) async {
    // the address is the engine's own, built rather than typed, so a period narrows the list without inventing a path
    final address = Uri.parse('$_base/accounting/accruals').replace(
      queryParameters: period.trim().isEmpty ? null : {'period': period.trim()},
    );
    final answer = await _client.get(address, headers: _headers);
    if (answer.statusCode != 200) throw Exception(_refusalOf(answer));
    final rows = jsonDecode(answer.body);
    if (rows is! List) return const [];
    return rows
        .whereType<Map<String, dynamic>>()
        .map(Accrual.fromJson)
        .toList();
  }

  /// Charge [period] with a cost it has used and nobody has billed.
  Future<Accrual> recordAccrual({
    required String period,
    required String expenseAccount,
    required ExactAmount amount,
    String description = '',
    String notes = '',
  }) async {
    final answer = await _client.post(
      Uri.parse('$_base/accounting/accruals'),
      headers: _headers,
      body: jsonEncode({
        'period': period.trim(),
        'expense_account': expenseAccount.trim(),
        'amount': amount.toDecimalString(),
        if (description.trim().isNotEmpty) 'description': description.trim(),
        if (notes.trim().isNotEmpty) 'notes': notes.trim(),
      }),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_refusalOf(answer));
    }
    return Accrual.fromJson(jsonDecode(answer.body) as Map<String, dynamic>);
  }

  /// Take an estimate back out, by reversing entry. The estimate itself is never edited.
  Future<Accrual> reverseAccrual(String accrualId) async {
    final answer = await _client.post(
      Uri.parse('$_base/accounting/accruals/reverse'),
      headers: _headers,
      body: jsonEncode({'accrual_id': accrualId}),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_refusalOf(answer));
    }
    return Accrual.fromJson(jsonDecode(answer.body) as Map<String, dynamic>);
  }

  Future<List<Prepayment>> prepayments() async {
    final answer = await _client.get(
      Uri.parse('$_base/accounting/prepayments'),
      headers: _headers,
    );
    if (answer.statusCode != 200) throw Exception(_refusalOf(answer));
    final rows = jsonDecode(answer.body);
    if (rows is! List) return const [];
    return rows
        .whereType<Map<String, dynamic>>()
        .map(Prepayment.fromJson)
        .toList();
  }

  Future<({List<UnregisteredPrepayment> items, String? next})>
  unregisteredPrepayments({String? cursor, bool cashOnly = false}) async {
    final endpoint = Uri.parse('$_base/accounting/prepayments').replace(
      queryParameters: {
        'reconciliation': cashOnly ? 'cash_only' : 'unregistered',
        if (cursor != null) 'cursor': cursor,
      },
    );
    final answer = await _client.get(endpoint, headers: _headers);
    if (answer.statusCode != 200) throw Exception(_refusalOf(answer));
    final body = jsonDecode(answer.body);
    if (body is! Map<String, dynamic> || body['supported'] != true) {
      throw Exception('This Book cannot scan for unregistered prepayments.');
    }
    return (
      items: ((body['items'] as List?) ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(UnregisteredPrepayment.fromJson)
          .toList(),
      next: body['next_cursor'] as String?,
    );
  }

  Future<PrepaymentRegisterPreview> previewPrepaymentRegister({
    required String journalId,
    required String coversFrom,
    required int months,
    required String expenseAccount,
  }) async {
    final endpoint = Uri.parse('$_base/accounting/prepayments').replace(
      queryParameters: {
        'reconciliation': 'register_preview',
        'journal_entry_id': journalId,
        'covers_from': coversFrom,
        'months': months.toString(),
        'expense_account': expenseAccount,
      },
    );
    final answer = await _client.get(endpoint, headers: _headers);
    if (answer.statusCode != 200) throw Exception(_refusalOf(answer));
    final body = jsonDecode(answer.body);
    if (body is! Map<String, dynamic> || body['status'] != 'draft') {
      throw Exception('The Book did not return a register preview.');
    }
    final register = body['register'] as Map<String, dynamic>;
    return PrepaymentRegisterPreview(
      total: register['total_amount'] as String,
      restoreToken: (body['restore_token'] as String?) ?? '',
      schedule: ((body['schedule'] as List?) ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(MonthShare.fromJson)
          .toList(),
    );
  }

  Future<void> restorePrepaymentRegister({
    required String journalId,
    required String coversFrom,
    required int months,
    required String expenseAccount,
    required String restoreToken,
  }) async {
    final answer = await _client.post(
      Uri.parse('$_base/accounting/prepayments'),
      headers: _headers,
      body: jsonEncode({
        'reconciliation': 'restore_register',
        'journal_entry_id': journalId,
        'covers_from': coversFrom,
        'months': months,
        'expense_account': expenseAccount,
        'restore_token': restoreToken,
      }),
    );
    if (answer.statusCode != 200) throw Exception(_refusalOf(answer));
  }

  /// Record money that has already left, for something the business will use over [months].
  Future<Prepayment> recordPrepayment({
    required String reference,
    required ExactAmount total,
    required int months,
    required String coversFrom,
    required String paidFrom,
    required String moneyAccount,
    required String expenseAccount,
    String description = '',
    String notes = '',
  }) async {
    final answer = await _client.post(
      Uri.parse('$_base/accounting/prepayments'),
      headers: _headers,
      body: jsonEncode({
        'reference_number': reference.trim(),
        'total_amount': total.toDecimalString(),
        'months': '$months',
        'covers_from': coversFrom.trim(),
        'paid_from': paidFrom.trim(),
        'money_account': moneyAccount.trim(),
        'expense_account': expenseAccount.trim(),
        if (description.trim().isNotEmpty) 'description': description.trim(),
        if (notes.trim().isNotEmpty) 'notes': notes.trim(),
      }),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_refusalOf(answer));
    }
    return Prepayment.fromJson(jsonDecode(answer.body) as Map<String, dynamic>);
  }

  /// Take one month's share out of the asset and into the cost.
  Future<Prepayment> releaseMonth({
    required String prepaymentId,
    required String period,
  }) async {
    final answer = await _client.post(
      Uri.parse('$_base/accounting/prepayments/release'),
      headers: _headers,
      body: jsonEncode({
        'prepayment_id': prepaymentId,
        'period': period.trim(),
      }),
    );
    if (answer.statusCode != 200 && answer.statusCode != 201) {
      throw Exception(_refusalOf(answer));
    }
    return Prepayment.fromJson(jsonDecode(answer.body) as Map<String, dynamic>);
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
    return 'The engine refused this: ${answer.statusCode}.';
  }
}
