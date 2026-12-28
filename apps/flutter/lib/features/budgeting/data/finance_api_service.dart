import 'dart:convert';
import 'package:vimbai_mobile_client/core/api/api_client.dart';
import 'package:vimbai_mobile_client/core/local_db/user_local_data.dart';
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/features/budgeting/data/budget_comparison.dart';
import 'package:vimbai_mobile_client/features/budgeting/data/financial_ratios_exchange.dart';
import 'package:vimbai_mobile_client/features/budgeting/models/finance_models.dart';
import 'package:connectivity_plus/connectivity_plus.dart';
import 'package:vimbai_mobile_client/core/local_db/database_helper.dart';
import 'package:uuid/uuid.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';

/// Finance service client.
///
/// Budgets are offline-first and live in the local SQLite store: Vimbai has
/// no remote budget CRUD store (the /budget family only exposes calculators
/// like prepare/monitor/variance-analysis). Remote endpoints that DO exist
/// are wired here:
///   POST /budget/variance-analysis   (detailed variance vs actuals)
///   POST /ratio-analysis/ratios      (financial ratios from live statements)
class FinanceApiService {
  final ApiClient _client = ApiClient();
  final String _varianceUrl = '${AppConfig.apiUrl}/budgeting';
  final String _ratiosUrl = '${AppConfig.apiUrl}/calc';

  final DatabaseHelper _dbHelper = DatabaseHelper();
  final AccountingApiService _accounting = AccountingApiService();

  String get _companyId => BookContext.instance.current?.id ?? 'default';

  Future<Map<String, String>> _getHeaders() async {
    final token = await UserLocalData.getAuthToken();
    return {
      'Content-Type': 'application/json',
      'Authorization': 'Bearer $token',
      ...BookContext.instance.headers(),
    };
  }

  // --- Budget CRUD (local store; offline-first by design) ---
  /// Saves a budget with its lines.
  ///
  /// A budget with no lines is an empty shell: the form collects a figure for
  /// each category, so the lines travel in the same call and are written
  /// before the caller is answered. Both the header and every line go through
  /// one path, offline or not - the local store is the source of truth for
  /// budgets (the /budget family only exposes calculators), and [isOffline]
  /// only says whether a replay will come back for these rows.
  Future<Budget> createBudget(
    BudgetCreate budgetCreate, {
    List<BudgetItemCreate> items = const [],
    bool isOffline = false,
  }) async {
    final connectivity = await (Connectivity().checkConnectivity());
    final isOfflineNow =
        connectivity.isEmpty || connectivity.contains(ConnectivityResult.none);
    final offline = isOffline || isOfflineNow;
    final now = DateTime.now();
    final budgetId = budgetCreate.id ?? const Uuid().v4();

    final budget = Budget(
      id: budgetId,
      name: budgetCreate.name,
      startDate: budgetCreate.startDate,
      endDate: budgetCreate.endDate,
      currency: budgetCreate.currency,
      description: budgetCreate.description,
      // Every line is named by the budget it belongs to and given an id here,
      // once, so a line can never be written under one budget and read back
      // under another.
      items: [
        for (final item in items)
          BudgetItem(
            id: item.id ?? const Uuid().v4(),
            budgetId: budgetId,
            category: item.category,
            accountNumber: item.accountNumber,
            budgetedAmount: item.budgetedAmount,
            budgetType: item.budgetType,
            createdAt: now,
            updatedAt: now,
          ),
      ],
      createdAt: now,
      updatedAt: now,
    );

    await _dbHelper.insertBudget(budget, isSynced: !offline);
    print(
      'Stored budget locally: ${budget.name} (${budget.items.length} lines)',
    );
    return budget;
  }

  Future<List<Budget>> getBudgets({bool forceRemote = false}) async {
    print('Fetching budgets from local DB.');
    return await _dbHelper.getBudgetsFromLocal();
  }

  Future<Budget> getBudgetById(String budgetId) async {
    final localBudget = await _dbHelper.getBudget(budgetId);
    if (localBudget != null) {
      return localBudget;
    }
    throw Exception('Budget $budgetId not found.');
  }

  // --- Budget Item CRUD (local store) ---
  Future<BudgetItem> createBudgetItem(
    String budgetId,
    BudgetItemCreate itemCreate, {
    bool isOffline = false,
  }) async {
    final localItem = BudgetItem(
      id: itemCreate.id ?? const Uuid().v4(),
      budgetId: budgetId,
      category: itemCreate.category,
      accountNumber: itemCreate.accountNumber,
      budgetedAmount: itemCreate.budgetedAmount,
      budgetType: itemCreate.budgetType,
      createdAt: DateTime.now(),
      updatedAt: DateTime.now(),
    );
    await _dbHelper.insertBudgetItem(budgetId, localItem, isSynced: !isOffline);
    print('Stored budget item locally: ${localItem.category}');
    return localItem;
  }

  // --- Remote compute: budget variance analysis ---
  /// A locally stored budget against what the ledger holds for its period.
  ///
  /// The ledger is read here, and the engine does the comparing. A line whose
  /// account the ledger does not hold comes back in
  /// [VarianceAnalysisResult.missing]; it is never counted as nothing spent.
  Future<VarianceAnalysisResult> getBudgetVarianceAnalysis(
    String budgetId, {
    double tolerancePercentage = 5.0,
  }) async {
    final budget = await _dbHelper.getBudget(budgetId);
    if (budget == null) {
      throw Exception('Budget $budgetId not found.');
    }
    final items = await _dbHelper.getBudgetItemsForBudget(budgetId);
    final namesAnAccount = items.any(
      (item) => item.accountNumber.trim().isNotEmpty,
    );
    final ledger = namesAnAccount
        ? await _accounting.getGeneralLedger(
            startDate: budget.startDate,
            endDate: budget.endDate,
          )
        : null;

    final headers = await _getHeaders();
    final response = await _client.post(
      Uri.parse('$_varianceUrl/variance-analysis'),
      headers: headers,
      body: json.encode({
        'company_id': _companyId,
        'budget_id': budgetId,
        'actual_results': budgetComparison(items, ledger),
        'tolerance_percentage': tolerancePercentage,
      }),
    );

    if (response.statusCode == 200) {
      return VarianceAnalysisResult.fromJson(
        budgetId: budgetId,
        budgetName: budget.name,
        json: json.decode(response.body) as Map<String, dynamic>,
      );
    } else {
      throw Exception('Failed to run variance analysis: ${response.body}');
    }
  }

  // --- Remote compute: financial ratios ---
  /// Financial ratios for the selected period, computed by the
  /// ratio-analysis-service from the caller's live balance sheet and
  /// income statement (fetched through the accounting service).
  Future<FinancialRatiosReport> getFinancialRatios(
    DateTime startDate,
    DateTime endDate,
  ) async {
    final balanceSheet = await _accounting.getBalanceSheet(endDate);
    final incomeStatement = await _accounting.getIncomeStatement(
      startDate,
      endDate,
    );

    final headers = await _getHeaders();
    final response = await _client.post(
      Uri.parse('$_ratiosUrl/ratio-analysis-ratios'),
      headers: headers,
      body: json.encode(
        financialRatiosRequest(
          companyId: _companyId,
          endDate: endDate,
          balanceSheet: balanceSheet,
          incomeStatement: incomeStatement,
        ),
      ),
    );

    if (response.statusCode == 200) {
      return financialRatiosReport(
        json.decode(response.body) as Map<String, dynamic>,
        startDate: startDate,
        endDate: endDate,
      );
    } else {
      throw Exception(
        'Failed to load financial ratios report: ${response.body}',
      );
    }
  }

  // --- Sync Offline Data ---
  Future<void> syncOfflineData() async {
    // Budgets and budget items are local-only; nothing to push remotely.
    // Journal-entry sync is handled by the accounting sync flow.
    await _dbHelper.getUnsyncedBudgets(); // kept for future use
  }
}
