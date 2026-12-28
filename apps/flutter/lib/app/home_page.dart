import 'package:flutter/material.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/authentication/data/auth_service.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';
import 'package:vimbai_mobile_client/features/books/models/book_models.dart';
import 'package:vimbai_mobile_client/features/books/data/book_sync_service.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/core/locale/language_page.dart';
import 'package:vimbai_mobile_client/features/authentication/presentation/change_password_page.dart';
import 'package:vimbai_mobile_client/features/authentication/presentation/two_step_settings_page.dart';
import 'package:vimbai_mobile_client/features/authentication/presentation/login_page.dart';
import 'package:connectivity_plus/connectivity_plus.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart'; // NEW
import 'package:vimbai_mobile_client/features/multimodal/presentation/multimodal_input_page.dart';
import 'package:vimbai_mobile_client/features/organisations/presentation/organisation_page.dart';
import 'package:vimbai_mobile_client/features/books/presentation/book_inbox_page.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/bank_accounts_page.dart';
import 'package:vimbai_mobile_client/features/books/presentation/books_page.dart';
import 'package:vimbai_mobile_client/core/offline/sync_service.dart';
import 'package:vimbai_mobile_client/features/books/presentation/create_book_wizard.dart';
import 'package:vimbai_mobile_client/features/books/presentation/book_settings_sheet.dart';
import 'package:vimbai_mobile_client/app/book_services_catalog.dart';
import 'package:vimbai_mobile_client/app/profile_banner.dart';
import 'package:vimbai_mobile_client/core/api/machine_profile.dart';
import 'package:vimbai_mobile_client/core/api/machine_profile_service.dart';
import 'package:vimbai_mobile_client/features/find/presentation/find_page.dart';

/// The features worth naming when a machine does not serve them, in the words their screens use.
///
/// A key is the prefix the app calls; the value is what a person calls it. Only features the app offers through a prefix a
/// profile can leave out are listed: accounting and book-sync are in every profile, so naming them would be noise.
const Map<String, String> _profileFeatures = {
  'bank-feed': 'bank accounts',
  'budget': 'budgets',
  'cash-flow-statement': 'the cash flow statement',
  'multimodal': 'document and photo input',
  'websocket': 'live updates',
};

class HomePage extends StatefulWidget {
  const HomePage({super.key, this.readBooks, this.backgroundWork = true});

  /// Whether the page reads the phone's own state on open: the machine's profile, the saved sort, the offline sync cycle
  /// and the connection. A test turns this off - it is checking the Book list, not the phone, and Flutter refuses to end a
  /// test while a periodic timer or an in-flight request is still pending.

  /// How this phone's Books are fetched, overridable so a test can drive the list without an engine or a local store.
  /// The app builds the page without it.
  final Future<List<VBook>> Function()? readBooks;

  /// See [_HomePageState]: on for the app, off in a test.
  final bool backgroundWork;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final AuthService _authService = AuthService();
  final AccountingApiService _accountingApiService =
      AccountingApiService(); // NEW
  final BookSyncService _bookSync = BookSyncService.instance;
  final ValueNotifier<int> _contextTicker = ValueNotifier<int>(0);
  ConnectivityResult _connectivityResult = ConnectivityResult.none;

  // Your Books on the home screen: searchable, sortable list.
  List<VBook> _books = [];
  bool _booksUnread = false;
  String _searchQuery = '';
  String _sortMode = 'nameAz';
  static const Map<String, String> _sortLabels = {
    'nameAz': 'Name A-Z',
    'nameZa': 'Name Z-A',
    'newest': 'Newest first',
    'oldest': 'Oldest first',
    'category': 'Category',
    'folder': 'Folder',
  };
  static const Map<String, IconData> _tierIcons = {
    'personal': Icons.person,
    'household': Icons.home,
    'group': Icons.groups,
    'business': Icons.business_center,
    'nonprofit': Icons.volunteer_activism,
  };

  /// What the machine says it serves, so a screen it will refuse is named before it is tapped.
  MachineProfile _profile = MachineProfile.everything;

  @override
  void initState() {
    super.initState();
    _hydrateBookContext();
    if (widget.backgroundWork) {
      _readProfile();
      _loadSortMode();
      SyncService.instance.start(); // offline outbox + cache refresh cycle
    }
    _loadBooks();
    BookContext.instance.addListener(() => _contextTicker.value++);
    if (widget.backgroundWork) _checkConnectivity();
    Connectivity().onConnectivityChanged.listen((
      List<ConnectivityResult> results,
    ) {
      setState(() {
        _connectivityResult = results.isEmpty
            ? ConnectivityResult.none
            : results.last;
      });
      if (!results.contains(ConnectivityResult.none)) {
        // NEW: Attempt sync when online
        _syncOfflineData();
      }
    });
  }

  Future<void> _checkConnectivity() async {
    final results = await Connectivity().checkConnectivity();
    _connectivityResult = results.isEmpty
        ? ConnectivityResult.none
        : results.last;
    setState(() {});
  }

  Future<void> _syncOfflineData() async {
    // NEW
    if (_connectivityResult != ConnectivityResult.none) {
      try {
        await _accountingApiService.syncOfflineJournalEntries();
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(
              content: Text('Offline Journal Entries synced successfully!'),
            ),
          );
        }
      } catch (e) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(
                'Offline entries were not sent just now: ${CouldNotRead.reasonOf(e)}',
              ),
            ),
          );
        }
      }
    }
  }

  /// Hydrate the app-wide Book context from the persisted active book so
  /// service clients send X-Book-ID from the moment the app opens.
  /// Read this phone's Books, and say so when the engine could not be asked.
  ///
  /// The fall-back to the local store is deliberate - a phone offline should still show the Books it holds - but a failed
  /// read is not an empty account: the screen says the list may be short rather than claiming there are no Books.
  Future<void> _loadBooks() async {
    final read = widget.readBooks;
    if (read != null) {
      try {
        final books = await read();
        if (mounted) {
          setState(() {
            _books = books;
            _booksUnread = false;
          });
        }
      } catch (_) {
        if (mounted) setState(() => _booksUnread = true);
      }
      return;
    }
    List<VBook> books;
    var unread = false;
    try {
      books = await _bookSync.refreshBooksFromServer();
    } catch (_) {
      unread = true;
      books = await _bookSync.localBooks();
    }
    if (mounted) {
      setState(() {
        _books = books;
        _booksUnread = unread;
      });
    }
  }

  Future<void> _loadSortMode() async {
    final prefs = await SharedPreferences.getInstance();
    final mode = prefs.getString('home_book_sort');
    if (mode != null && _sortLabels.containsKey(mode) && mounted) {
      setState(() => _sortMode = mode);
    }
  }

  Future<void> _setSortMode(String mode) async {
    setState(() => _sortMode = mode);
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('home_book_sort', mode);
  }

  /// Search + sort the Books list for the home screen.
  List<VBook> _filteredBooks() {
    final q = _searchQuery.trim().toLowerCase();
    final list = _books.where((b) {
      if (q.isEmpty) return true;
      return b.name.toLowerCase().contains(q) ||
          b.tier.toLowerCase().contains(q) ||
          b.folder.toLowerCase().contains(q);
    }).toList();
    switch (_sortMode) {
      case 'nameZa':
        list.sort((a, b) => b.name.compareTo(a.name));
      case 'newest':
        list.sort(
          (a, b) => (b.createdAt?.millisecondsSinceEpoch ?? 0).compareTo(
            a.createdAt?.millisecondsSinceEpoch ?? 0,
          ),
        );
      case 'oldest':
        list.sort(
          (a, b) => (a.createdAt?.millisecondsSinceEpoch ?? 0).compareTo(
            b.createdAt?.millisecondsSinceEpoch ?? 0,
          ),
        );
      case 'category':
        list.sort((a, b) {
          final c = a.tier.compareTo(b.tier);
          return c != 0 ? c : a.name.compareTo(b.name);
        });
      case 'folder':
        list.sort((a, b) {
          final c = a.folder.compareTo(b.folder);
          return c != 0 ? c : a.name.compareTo(b.name);
        });
      default:
        list.sort((a, b) => a.name.compareTo(b.name));
    }
    return list;
  }

  /// Make the tapped Book the active context for every service call.
  Future<void> _activateBook(VBook b) async {
    if (b.isPendingInvitation) {
      // invitations are accepted on the Books page
      await _openBooksPage();
      return;
    }
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('active_book_id', b.id);
    await _hydrateBookContext();
    await _loadBooks();
  }

  Future<void> _openBooksPage() async {
    await Navigator.of(
      context,
    ).push(MaterialPageRoute(builder: (context) => const BooksPage()));
    await _loadBooks();
  }

  /// Per-Book settings (rename, folder, members, sync) - the kebab menu
  /// on each Book card. Applies to that Book only.
  void _openBookSettings(VBook b) {
    final folders = _books
        .map((x) => x.folder)
        .where((f) => f.isNotEmpty)
        .toSet()
        .toList();
    showBookSettingsSheet(context, b, folders, onChanged: _loadBooks);
  }

  Future<void> _startNewBook() async {
    final created = await Navigator.of(context).push<String>(
      MaterialPageRoute(builder: (context) => const CreateBookWizardPage()),
    );
    if (created is String && created.isNotEmpty) {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setString('active_book_id', created);
      await _hydrateBookContext();
    }
    await _loadBooks();
  }

  Future<void> _hydrateBookContext() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final activeId = prefs.getString('active_book_id');
      if (activeId == null) return;
      List<VBook> books;
      try {
        books = await _bookSync.refreshBooksFromServer();
      } catch (_) {
        books = await _bookSync.localBooks();
      }
      for (final b in books) {
        if (b.id == activeId && b.membershipStatus == 'active') {
          BookContext.instance.setBook(
            BookContextBook(
              id: b.id,
              name: b.name,
              tier: b.tier,
              yourRole: b.yourRole,
              source: 'sync',
            ),
          );
          return;
        }
      }
    } catch (_) {
      // offline or not logged in yet - BooksPage will hydrate later
    }
  }

  /// Builds a full-width navigation button that pushes [page].
  Widget _navButton(BuildContext context, String label, Widget page) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 10.0),
      child: ElevatedButton(
        onPressed: () {
          Navigator.of(
            context,
          ).push(MaterialPageRoute(builder: (context) => page));
        },
        child: Text(label),
      ),
    );
  }

  /// A password change retires every session this person holds, this phone's included, so it ends at the sign-in screen
  /// with the reason rather than a home page that stops working quietly.
  Future<void> _changePassword() async {
    final changed = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => ChangePasswordPage(authService: _authService),
      ),
    );
    if (changed != true || !mounted) return;
    Navigator.of(
      context,
    ).pushReplacement(MaterialPageRoute(builder: (_) => const LoginPage()));
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text(
          'Password changed. Sign in with the new one; your other devices were signed out.',
        ),
      ),
    );
  }

  Future<void> _readProfile() async {
    final profile = await const MachineProfileService().read();
    if (mounted) {
      setState(() => _profile = profile);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(context.say('Vimbai')),
        actions: [
          IconButton(
            icon: const Icon(Icons.search),
            tooltip: context.say('Find in this Book'),
            onPressed: () => Navigator.of(
              context,
            ).push(MaterialPageRoute(builder: (_) => const FindPage())),
          ),
          IconButton(
            icon: const Icon(Icons.apartment),
            tooltip: context.say('Your organisations'),
            onPressed: () => Navigator.of(
              context,
            ).push(MaterialPageRoute(builder: (_) => const OrganisationPage())),
          ),
          IconButton(
            icon: const Icon(Icons.shield_outlined),
            tooltip: context.say('Two-step sign-in'),
            onPressed: () => Navigator.of(context).push(
              MaterialPageRoute(
                builder: (_) => TwoStepSettingsPage(authService: _authService),
              ),
            ),
          ),
          IconButton(
            icon: const Icon(Icons.lock_reset),
            tooltip: context.say('Change password'),
            onPressed: _changePassword,
          ),
          IconButton(
            icon: const Icon(Icons.translate),
            tooltip: context.say('Language'),
            onPressed: () => Navigator.of(
              context,
            ).push(MaterialPageRoute(builder: (_) => const LanguagePage())),
          ),
          IconButton(
            icon: const Icon(Icons.logout),
            tooltip: context.say('Sign out'),
            onPressed: () async {
              await _authService.logout();
              if (mounted) {
                Navigator.of(context).pushReplacement(
                  MaterialPageRoute(builder: (context) => const LoginPage()),
                );
              }
            },
          ),
          IconButton(
            // NEW: Manual Sync Button
            icon: const Icon(Icons.cloud_upload),
            onPressed: _connectivityResult == ConnectivityResult.none
                ? null
                : _syncOfflineData,
            tooltip: context.say('Sync Offline Data'),
          ),
        ],
      ),
      // Floating "create a Book" button - bottom-right, extended so it
      // is immediately visible when the app opens.
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _startNewBook,
        icon: const Icon(Icons.add),
        label: Text(context.say('Start a Book')),
      ),
      body: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(16.0),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              ProfileBanner(profile: _profile, features: _profileFeatures),
              // ------------------------------------------------------
              // Active Book context - every service call below runs
              // inside the selected Book (X-Book-ID via gateway).
              // ------------------------------------------------------
              ValueListenableBuilder<int>(
                valueListenable: _contextTicker,
                builder: (context, _, __) {
                  final b = BookContext.instance.current;
                  return Card(
                    color: b == null
                        ? null
                        : Theme.of(context).colorScheme.primaryContainer,
                    child: ListTile(
                      leading: Icon(b == null ? Icons.person : Icons.book),
                      title: Text(
                        b == null ? context.say('Personal context') : b.name,
                      ),
                      subtitle: Text(
                        b == null
                            ? context.say('tap to choose a Book context')
                            : 'your ${b.tier} Book - you are ${b.yourRole}',
                      ),
                      onTap: () {
                        Navigator.of(context).push(
                          MaterialPageRoute(
                            builder: (context) => const BooksPage(),
                          ),
                        );
                      },
                    ),
                  );
                },
              ),
              const SizedBox(height: 16),

              // ------------------------------------------------------
              // Your Books - searchable, sortable list of every Book the
              // user created. Tapping one makes it the active context.
              // ------------------------------------------------------
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Expanded(
                        child: Text(
                          context.say('YOUR BOOKS'),
                          style: Theme.of(context).textTheme.titleMedium,
                        ),
                      ),
                      IconButton(
                        icon: const Icon(Icons.add),
                        tooltip: context.say('Start a Book'),
                        onPressed: _startNewBook,
                      ),
                      PopupMenuButton<String>(
                        icon: const Icon(Icons.sort),
                        tooltip: context.say('Sort books'),
                        onSelected: _setSortMode,
                        itemBuilder: (ctx) => _sortLabels.entries
                            .map(
                              (e) => PopupMenuItem(
                                value: e.key,
                                child: Row(
                                  children: [
                                    if (e.key == _sortMode)
                                      const Icon(Icons.check, size: 18)
                                    else
                                      const SizedBox(width: 18),
                                    const SizedBox(width: 8),
                                    Text(e.value),
                                  ],
                                ),
                              ),
                            )
                            .toList(),
                      ),
                    ],
                  ),
                  TextField(
                    onChanged: (v) => setState(() => _searchQuery = v),
                    decoration: InputDecoration(
                      hintText: context.say(
                        'Search books by name, folder or category',
                      ),
                      prefixIcon: const Icon(Icons.search),
                      isDense: true,
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(12),
                      ),
                    ),
                  ),
                  const SizedBox(height: 8),
                  if (_books.isEmpty)
                    Padding(
                      padding: const EdgeInsets.symmetric(vertical: 12),
                      child: _searchQuery.trim().isNotEmpty
                          ? Text(
                              context.say('No books match your search'),
                              style: Theme.of(context).textTheme.bodySmall,
                            )
                          : _booksUnread
                          ? Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  'Your Books could not be read just now, so this list may be short. They are kept on the server, not lost.',
                                  style: Theme.of(context).textTheme.bodySmall,
                                ),
                                const SizedBox(height: 4),
                                TextButton(
                                  onPressed: _loadBooks,
                                  child: Text(context.say('Try again')),
                                ),
                              ],
                            )
                          : TextButton.icon(
                              onPressed: _openBooksPage,
                              icon: const Icon(Icons.add),
                              label: Text(
                                context.say('No Books yet - create your first'),
                              ),
                            ),
                    )
                  else
                    ..._filteredBooks().map((b) {
                      final active = b.id == BookContext.instance.current?.id;
                      final invited = b.isPendingInvitation;
                      return Card(
                        margin: const EdgeInsets.symmetric(vertical: 4),
                        color: active
                            ? Theme.of(context).colorScheme.primaryContainer
                            : null,
                        child: ListTile(
                          dense: true,
                          leading: Icon(_tierIcons[b.tier] ?? Icons.book),
                          title: Text(b.name),
                          subtitle: Text(
                            b.folder.isEmpty
                                ? b.tier
                                : '${b.folder} - ${b.tier}',
                          ),
                          trailing: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              if (invited)
                                Chip(label: Text(context.say('invited')))
                              else if (active)
                                const Icon(Icons.check_circle),
                              IconButton(
                                icon: const Icon(Icons.more_vert),
                                tooltip: context.say('Book settings'),
                                onPressed: () => _openBookSettings(b),
                              ),
                            ],
                          ),
                          onTap: () => _activateBook(b),
                          onLongPress: _openBooksPage,
                        ),
                      );
                    }),
                  TextButton(
                    onPressed: _openBooksPage,
                    child: Text(
                      context.say('Manage books, folders and members'),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 16),

              // ------------------------------------------------------
              // Services for this Book - each Book type (personal,
              // household, group, business, nonprofit) has its own
              // corresponding services, shown for the active Book.
              // ------------------------------------------------------
              ValueListenableBuilder<int>(
                valueListenable: _contextTicker,
                builder: (context, _, __) {
                  final b = BookContext.instance.current;
                  if (b == null) {
                    return Card(
                      child: Padding(
                        padding: const EdgeInsets.all(12),
                        child: Column(
                          children: [
                            Text(
                              context.say(
                                'Start or select a Book to see its services.',
                              ),
                            ),
                            TextButton(
                              onPressed: _openBooksPage,
                              child: Text(context.say('Open Books')),
                            ),
                          ],
                        ),
                      ),
                    );
                  }
                  final entries = servicesForTier(b.tier);
                  return Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        '${context.say('Services for this Book')}: ${context.say(kTierLabels[b.tier] ?? b.tier)}',
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
                      const SizedBox(height: 4),
                      Text(
                        'These services run inside "${b.name}".',
                        style: Theme.of(context).textTheme.bodySmall,
                      ),
                      const SizedBox(height: 8),
                      ...entries.map(
                        (e) => Card(
                          margin: const EdgeInsets.symmetric(vertical: 4),
                          child: ListTile(
                            leading: Icon(e.icon),
                            title: Text(context.say(e.title)),
                            subtitle: Text(context.say(e.description)),
                            trailing: const Icon(Icons.chevron_right),
                            onTap: () => Navigator.of(
                              context,
                            ).push(MaterialPageRoute(builder: e.page)),
                          ),
                        ),
                      ),
                    ],
                  );
                },
              ),
              const SizedBox(height: 20),

              // ------------------------------------------------------
              // General tools - available in every Book
              // ------------------------------------------------------
              Text(
                context.say('General tools:'),
                style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: 10),
              _navButton(
                context,
                'Book inbox - capture and organize records',
                const BookInboxPage(),
              ),
              _navButton(
                context,
                'Process Image/Audio',
                const MultimodalInputPage(),
              ),
              _navButton(
                context,
                'Manage Bank Accounts',
                const BankAccountsPage(),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
