// Books page - one app, every audience.
//
// Lists the user's Books (personal, household/family, group, business),
// lets them create new Books, accept invitations, invite members with
// per-membership roles, and run an on-demand sync. The active Book is
// stored locally and scopes the rest of the client.

import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:vimbai_mobile_client/features/books/models/book_models.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';
import 'package:vimbai_mobile_client/features/books/data/book_sync_service.dart';
import 'package:vimbai_mobile_client/features/books/presentation/book_inbox_page.dart';
import 'package:vimbai_mobile_client/features/books/presentation/create_book_wizard.dart';
import 'package:vimbai_mobile_client/features/books/presentation/no_books_yet.dart';
import 'package:vimbai_mobile_client/features/books/presentation/book_settings_sheet.dart';
import 'package:vimbai_mobile_client/features/npo/data/npo_scale_service.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class BooksPage extends StatefulWidget {
  const BooksPage({super.key});

  @override
  State<BooksPage> createState() => _BooksPageState();
}

class _BooksPageState extends State<BooksPage> {
  final BookSyncService _sync = BookSyncService.instance;
  final NpoScaleService _scale = NpoScaleService.instance;
  List<VBook> _books = [];
  List<BookContextBook> _orgBooks = [];
  bool _loading = true;
  String? _error;
  String? _activeBookId;

  static const Map<String, IconData> _tierIcons = {
    'personal': Icons.person,
    'household': Icons.home,
    'group': Icons.groups,
    'business': Icons.business_center,
    'nonprofit': Icons.volunteer_activism,
  };

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final books = await _sync.refreshBooksFromServer();
      final orgBooks = await _loadOrgBooks();
      final prefs = await SharedPreferences.getInstance();
      if (!mounted) return;
      setState(() {
        _books = books;
        _orgBooks = orgBooks;
        _activeBookId = prefs.getString('active_book_id');
        _loading = false;
      });
      _hydrateContext();
    } catch (e) {
      final local = await _sync.localBooks();
      if (!mounted) return;
      setState(() {
        _books = local;
        _loading = false;
        _error = context.say('Offline - showing local books only');
      });
    }
  }

  /// Organization Books: real Books wired to each of the user's orgs
  /// (company, partnership, sole trader, NPO - any scale band). Fetched
  /// independently so a scale-service outage never hides personal Books.
  Future<List<BookContextBook>> _loadOrgBooks() async {
    try {
      final orgs = await _scale.myOrgs();
      final out = <BookContextBook>[];
      for (final org in orgs) {
        final b = await _scale.orgBook(org.id);
        if (b != null) {
          b['name'] = (b['name'] as String?) ?? org.name;
          out.add(BookContextBook.fromJson(b, source: 'org'));
        }
      }
      return out;
    } catch (_) {
      return [];
    }
  }

  /// Keep the app-wide BookContext in sync with the active selection so
  /// every service client sends X-Book-ID for the right context.
  void _hydrateContext() {
    final id = _activeBookId;
    if (id == null) {
      BookContext.instance.clear();
      return;
    }
    for (final b in _books) {
      if (b.id == id && b.membershipStatus == 'active') {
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
    for (final b in _orgBooks) {
      if (b.id == id) {
        BookContext.instance.setBook(b);
        return;
      }
    }
    BookContext.instance.clear();
  }

  Future<void> _setActive(String bookId) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('active_book_id', bookId);
    if (!mounted) return;
    setState(() => _activeBookId = bookId);
    _hydrateContext();
  }

  Future<void> _createBook() async {
    // Start a Book: choose category -> name it -> create (full wizard).
    final created = await Navigator.of(context).push<String>(
      MaterialPageRoute(builder: (context) => const CreateBookWizardPage()),
    );
    if (created is String && created.isNotEmpty) {
      // The freshly created Book becomes the active Book context right away.
      await _setActive(created);
    }
    await _load();
  }

  /// Books organized into folders: returns folder names sorted, with
  /// books sorted by name inside each folder.
  Map<String, List<VBook>> _folders(List<VBook> books) {
    final byFolder = <String, List<VBook>>{};
    for (final b in books) {
      byFolder.putIfAbsent(b.folder, () => []).add(b);
    }
    final keys = byFolder.keys.where((f) => f.isNotEmpty).toList()..sort();
    if (byFolder.containsKey('')) {
      keys.add(''); // unfiled Books come last
    }
    return {
      for (final k in keys)
        k: byFolder[k]!..sort((a, b) => a.name.compareTo(b.name)),
    };
  }

  /// Move a Book into a folder ("" unfiles it).
  Future<void> _moveToFolder(VBook book) async {
    final folders =
        _books.map((b) => b.folder).where((f) => f.isNotEmpty).toSet().toList()
          ..sort();
    final ctrl = TextEditingController(text: book.folder);
    final folder = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDialog) {
          return AlertDialog(
            title: Text(context.sayWith('Move "{book}"', {'book': book.name})),
            content: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (folders.isNotEmpty)
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      ...folders.map(
                        (f) => ChoiceChip(
                          label: Text(f),
                          selected: ctrl.text == f,
                          onSelected: (_) => setDialog(() => ctrl.text = f),
                        ),
                      ),
                      ActionChip(
                        avatar: const Icon(
                          Icons.create_new_folder_outlined,
                          size: 18,
                        ),
                        label: Text(context.say('New')),
                        onPressed: () async {
                          final c2 = TextEditingController();
                          final name = await showDialog<String>(
                            context: ctx,
                            builder: (ctx2) => AlertDialog(
                              title: Text(context.say('New folder')),
                              content: TextField(
                                controller: c2,
                                autofocus: true,
                                maxLength: 120,
                                decoration: InputDecoration(
                                  labelText: context.say('Folder name'),
                                ),
                              ),
                              actions: [
                                TextButton(
                                  onPressed: () => Navigator.pop(ctx2),
                                  child: Text(context.say('Cancel')),
                                ),
                                ElevatedButton(
                                  onPressed: () =>
                                      Navigator.pop(ctx2, c2.text.trim()),
                                  child: Text(context.say('Add')),
                                ),
                              ],
                            ),
                          );
                          if (name != null && name.isNotEmpty) {
                            setDialog(() => ctrl.text = name);
                          }
                        },
                      ),
                    ],
                  ),
                const SizedBox(height: 12),
                TextField(
                  controller: ctrl,
                  maxLength: 120,
                  decoration: InputDecoration(
                    labelText: context.say('Folder name (empty = no folder)'),
                  ),
                ),
              ],
            ),
            actions: [
              TextButton(
                onPressed: () => Navigator.pop(ctx),
                child: Text(context.say('Cancel')),
              ),
              ElevatedButton(
                onPressed: () => Navigator.pop(ctx, ctrl.text.trim()),
                child: Text(context.say('Move')),
              ),
            ],
          );
        },
      ),
    );
    if (folder == null) return;
    try {
      await _sync.updateBook(book.id, folder: folder);
      await _load();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              folder.isEmpty
                  ? context.say('Book unfiled')
                  : context.sayWith('Moved to "{folder}"', {'folder': folder}),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('That Book was not moved: {reason}', {
                'reason': CouldNotRead.reasonOf(e),
              }),
            ),
          ),
        );
      }
    }
  }

  /// Per-Book settings sheet (kebab menu) - rename, description,
  /// folder, members and sync for THIS Book only.
  void _openBookSettings(VBook b) {
    final folders = _books
        .map((x) => x.folder)
        .where((f) => f.isNotEmpty)
        .toSet()
        .toList();
    showBookSettingsSheet(context, b, folders, onChanged: _load);
  }

  /// Long-press actions on a Book: move to a folder, invite members.
  Future<void> _bookActions(VBook book, String folder) async {
    final canInvite = book.yourRole == 'owner' || book.yourRole == 'admin';
    final action = await showModalBottomSheet<String>(
      context: context,
      builder: (ctx) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text(
                book.name,
                style: Theme.of(context).textTheme.titleMedium,
              ),
            ),
            ListTile(
              leading: const Icon(Icons.inbox_outlined),
              title: Text(
                context.say('Book inbox - capture & organize records'),
              ),
              onTap: () => Navigator.pop(ctx, 'inbox'),
            ),
            ListTile(
              leading: const Icon(Icons.drive_file_move_outline),
              title: Text(
                context.say(
                  folder.isEmpty ? 'Move to folder' : 'Change folder',
                ),
              ),
              onTap: () => Navigator.pop(ctx, 'move'),
            ),
            if (canInvite)
              ListTile(
                leading: const Icon(Icons.person_add_alt),
                title: Text(context.say('Invite member')),
                onTap: () => Navigator.pop(ctx, 'invite'),
              ),
            if (folder.isNotEmpty)
              ListTile(
                leading: const Icon(Icons.folder_off_outlined),
                title: Text(context.say('Remove from folder')),
                onTap: () => Navigator.pop(ctx, 'unfile'),
              ),
            const SizedBox(height: 8),
          ],
        ),
      ),
    );
    switch (action) {
      case 'move':
        await _moveToFolder(book);
      case 'inbox':
        await _setActive(book.id);
        if (mounted) {
          Navigator.of(context).push(
            MaterialPageRoute(builder: (context) => const BookInboxPage()),
          );
        }
      case 'invite':
        await _invite(book.id);
      case 'unfile':
        try {
          await _sync.updateBook(book.id, folder: '');
          await _load();
        } catch (e) {
          if (mounted) {
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(
                content: Text(
                  context.sayWith(
                    'That Book was not taken out of its folder: {reason}',
                    {'reason': CouldNotRead.reasonOf(e)},
                  ),
                ),
              ),
            );
          }
        }
    }
  }

  Future<void> _invite(String bookId) async {
    final nameCtrl = TextEditingController();
    String role = 'bookkeeper';
    final res = await showDialog<Map<String, String>>(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (ctx, setDialog) {
            return AlertDialog(
              title: Text(context.say('Invite member')),
              content: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  TextField(
                    controller: nameCtrl,
                    decoration: InputDecoration(
                      labelText: context.say('Username or email'),
                      helperText: context.say('The name they signed up with'),
                    ),
                  ),
                  DropdownButton<String>(
                    value: role,
                    items: [
                      DropdownMenuItem(
                        value: 'admin',
                        child: Text(context.say('Admin')),
                      ),
                      DropdownMenuItem(
                        value: 'treasurer',
                        child: Text(context.say('Treasurer')),
                      ),
                      DropdownMenuItem(
                        value: 'bookkeeper',
                        child: Text(context.say('Bookkeeper')),
                      ),
                      DropdownMenuItem(
                        value: 'viewer',
                        child: Text(context.say('Viewer')),
                      ),
                    ],
                    onChanged: (v) => setDialog(() => role = v ?? role),
                  ),
                ],
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text(context.say('Cancel')),
                ),
                ElevatedButton(
                  onPressed: () => Navigator.pop(ctx, {
                    'username': nameCtrl.text.trim(),
                    'role': role,
                  }),
                  child: Text(context.say('Invite')),
                ),
              ],
            );
          },
        );
      },
    );
    if (res == null || (res['username'] ?? '').isEmpty) return;
    try {
      final person = await _sync.inviteMemberByUsername(
        bookId,
        res['username']!,
        res['role']!,
      );
      if (mounted) {
        final name = (person['full_name'] as String?)?.trim();
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('Invitation sent to {name}', {
                'name': name == null || name.isEmpty
                    ? '${person['username']}'
                    : name,
              }),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('Nobody was invited: {reason}', {
                'reason': CouldNotRead.reasonOf(e),
              }),
            ),
          ),
        );
      }
    }
  }

  Future<void> _accept(VBook book) async {
    try {
      await _sync.acceptInvite(book.id);
      await _load();
    } catch (e) {
      // a refusal that came with a sentence for a person is shown as it stands; anything else is named as a failure.
      // Either way the list is reloaded, because an accepted invitation whose key could not be opened is a real
      // membership on the server - leaving the row looking "invited" would invite a second tap that cannot help.
      final said = e is BookKeyUnavailableException
          ? e.message
          : context.sayWith('That invitation was not accepted: {reason}', {
              'reason': CouldNotRead.reasonOf(e),
            });
      await _load();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(said)));
    }
  }

  Future<void> _syncNow() async {
    try {
      final results = await _sync.syncAllSharedBooks();
      var pushed = 0;
      var pulled = 0;
      for (final r in results.values) {
        pushed += r['pushed'] ?? 0;
        pulled += r['pulled'] ?? 0;
      }
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('Synced: pushed {pushed}, pulled {pulled}', {
                'pushed': '$pushed',
                'pulled': '$pulled',
              }),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('The sync did not run: {reason}', {
                'reason': CouldNotRead.reasonOf(e),
              }),
            ),
          ),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(context.say('Your Books')),
        actions: [
          IconButton(
            icon: const Icon(Icons.sync),
            tooltip: context.say('Sync now'),
            onPressed: _syncNow,
          ),
          IconButton(
            icon: const Icon(Icons.add),
            tooltip: context.say('New book'),
            onPressed: _createBook,
          ),
        ],
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : RefreshIndicator(
              onRefresh: _load,
              child: ListView(
                children: [
                  if (_error != null)
                    Padding(
                      padding: const EdgeInsets.all(12),
                      child: Text(
                        _error!,
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ),
                  // Nothing to list and nothing went wrong: this is a first run, so say what a Book is and offer the door.
                  if (_books.isEmpty &&
                      _orgBooks.isEmpty &&
                      _error == null &&
                      !_loading)
                    NoBooksYet(onCreate: _createBook),
                  ..._folders(_books).entries.expand((entry) {
                    final folder = entry.key;
                    final books = entry.value;
                    return [
                      if (folder.isNotEmpty)
                        Padding(
                          padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
                          child: Row(
                            children: [
                              const Icon(Icons.folder_outlined, size: 18),
                              const SizedBox(width: 6),
                              Text(
                                folder,
                                style: Theme.of(context).textTheme.titleSmall,
                              ),
                            ],
                          ),
                        ),
                      ...books.map((b) {
                        final isActive = b.id == _activeBookId;
                        final invited = b.isPendingInvitation;
                        return Card(
                          color: isActive
                              ? Theme.of(context).colorScheme.primaryContainer
                              : null,
                          child: ListTile(
                            leading: Icon(_tierIcons[b.tier] ?? Icons.book),
                            title: Text(b.name),
                            subtitle: Text(
                              '${b.tier} - you are ${b.yourRole}'
                              '${invited ? ' (invited)' : ''}',
                            ),
                            trailing: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                if (invited)
                                  TextButton(
                                    onPressed: () => _accept(b),
                                    child: Text(context.say('Accept')),
                                  )
                                else if (isActive)
                                  const Icon(Icons.check_circle),
                                IconButton(
                                  icon: const Icon(Icons.more_vert),
                                  tooltip: context.say('Book settings'),
                                  onPressed: () => _openBookSettings(b),
                                ),
                              ],
                            ),
                            onTap: invited ? null : () => _setActive(b.id),
                            onLongPress: () => _bookActions(b, entry.key),
                          ),
                        );
                      }),
                    ];
                  }),
                  if (_orgBooks.isNotEmpty) ...[
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 20, 16, 4),
                      child: Text(
                        context.say('ORGANIZATION BOOKS'),
                        style: Theme.of(context).textTheme.labelSmall,
                      ),
                    ),
                    ..._orgBooks.map((b) {
                      final isActive = b.id == _activeBookId;
                      return Card(
                        color: isActive
                            ? Theme.of(context).colorScheme.primaryContainer
                            : null,
                        child: ListTile(
                          leading: const Icon(Icons.corporate_fare),
                          title: Text(b.name),
                          subtitle: Text(
                            'org book - ${b.tier} - you are ${b.yourRole}',
                          ),
                          trailing: isActive
                              ? const Icon(Icons.check_circle)
                              : null,
                          onTap: () => _setActive(b.id),
                        ),
                      );
                    }),
                  ],
                  const SizedBox(height: 24),
                ],
              ),
            ),
    );
  }
}
