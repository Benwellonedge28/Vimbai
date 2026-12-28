import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:vimbai_mobile_client/core/locale/held_locales.g.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/features/authentication/presentation/login_page.dart';
import 'package:vimbai_mobile_client/app/home_page.dart';
import 'package:vimbai_mobile_client/features/authentication/data/auth_service.dart';
import 'package:vimbai_mobile_client/core/api/api_client.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // every request tops the session up first: an access token lasts an hour, and a phone left open past that used to keep
  // sending a dead one and calling itself signed in
  final auth = AuthService();
  ApiClient.beforeRequest = auth.refreshSession;
  final language = await Language.load(
    WidgetsBinding.instance.platformDispatcher.locale,
  );
  runApp(LanguageScope(language: language, child: const MyApp()));
}

class MyApp extends StatefulWidget {
  const MyApp({super.key});

  @override
  State<MyApp> createState() => _MyAppState();
}

class _MyAppState extends State<MyApp> {
  final AuthService _authService = AuthService();
  final GlobalKey<NavigatorState> _navigator = GlobalKey<NavigatorState>();
  bool _isLoggedIn = false;
  bool _isLoading = true;

  @override
  void initState() {
    super.initState();
    // a session the engine has ended puts the sign-in screen back, rather than leaving a home page that fails on every
    // screen; the callback is dropped with the widget so a rebuilt app is not told twice
    AuthService.onSessionEnded = () {
      _navigator.currentState?.pushAndRemoveUntil(
        MaterialPageRoute(builder: (context) => const LoginPage()),
        (route) => false,
      );
    };
    _checkLoginStatus();
  }

  @override
  void dispose() {
    AuthService.onSessionEnded = null;
    super.dispose();
  }

  Future<void> _checkLoginStatus() async {
    _isLoggedIn = await _authService.isLoggedIn();
    setState(() {
      _isLoading = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    final language = LanguageScope.maybeOf(context);
    return MaterialApp(
      navigatorKey: _navigator,
      title: 'Vimbai Mobile Client',
      // the app's own words come from its language; Material's own buttons and dates come from flutter_localizations
      locale: language?.locale,
      supportedLocales: [
        for (final one in heldLocales)
          Locale(
            one.tag.split('-').first,
            one.tag.contains('-') ? one.tag.split('-').last : null,
          ),
      ],
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      theme: ThemeData(primarySwatch: Colors.blue),
      home: _isLoading
          ? const Scaffold(body: Center(child: CircularProgressIndicator()))
          : (_isLoggedIn ? const HomePage() : const LoginPage()),
    );
  }
}
