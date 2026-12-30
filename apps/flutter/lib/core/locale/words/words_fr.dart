// The app's words in French, by their English words. A word missing here is shown in English.

const Map<String, String> wordsFr = {
  'Personal finance': 'Finances personnelles',
  'Budgets': 'Budgets',
  'Bank accounts': 'Comptes bancaires',
  'Household finance': 'Finances du foyer',
  'Group savings': 'Épargne de groupe',
  'Non-profit organizations': 'Associations à but non lucratif',
  'Balance sheet': 'Bilan',
  'Income statement': 'Compte de résultat',
  'Proof nothing has changed': 'Preuve que rien n\'a changé',
  'How the year has gone': 'Comment s\'est passée l\'année',
  'What I measure': 'Ce que je mesure',
  'How am I doing': 'Où en suis-je',
  'Books in order': 'Livres en ordre',
  'What you owe the taxman': 'Ce que vous devez au fisc',
  'The tax ledger': 'Le grand livre des taxes',
  'The currencies you keep': 'Les monnaies que vous tenez',
  'The taxes you charge': 'Les taxes que vous facturez',
  'The discounts you give': 'Les remises que vous accordez',
  'Close the month': 'Clôturer le mois',
  'Where you stand': 'Où vous en êtes',
  'Everyone you bill': 'Tous ceux que vous facturez',
  'Sales invoices': 'Factures de vente',
  'What you owe': 'Ce que vous devez',
  'When you must pay': 'Quand vous devez payer',
  'What you planned': 'Ce que vous aviez prévu',
  'Things you own': 'Ce que vous possédez',
  'Payroll': 'Paie',
  'Cash book': 'Livre de caisse',
  'Chart of accounts': 'Plan comptable',
  'Groups of accounts': 'Groupes de comptes',
  'Journal entries': 'Écritures de journal',
  'Ledger': 'Grand livre',
  'General ledger': 'Grand livre général',
  'Bank statement': 'Relevé bancaire',
  'Who owes you': 'Qui vous doit',
  'Trial balance': 'Balance de vérification',
  'Cash flow statement': 'Tableau des flux de trésorerie',
  'Restate the month': 'Réévaluer le mois',
  'Your first day': 'Votre premier jour',
  'Stock bought on account': 'Stock acheté à crédit',
  'What the rules did': 'Ce que les règles ont fait',
  'Record what happened': 'Noter ce qui s\'est passé',
  'An expense': 'Une dépense',
  'A cost not yet billed': 'Un coût pas encore facturé',
  'Paid up front': 'Payé d\'avance',
  'Wear on what you own': 'L\'usure de vos biens',
  'What you expect not to be paid': 'Ce que vous ne pensez pas être payé',
  'Closing the year': 'Clôturer l\'année',
  'When your year starts': 'Quand votre année commence',
  'What comes back by itself': 'Ce qui revient tout seul',
  'Where your business is': 'Où se trouve votre entreprise',
  'Countries you are in': 'Les pays où vous êtes',
  'A day in other calendars': 'Un jour dans d\'autres calendriers',
  'Working days and holidays': 'Jours ouvrés et jours fériés',
  'Stock that is not what the books say':
      'Le stock qui ne correspond pas aux livres',
  'Money that could not be placed': 'L\'argent qui n\'a pas pu être classé',
  'Goods back from a customer': 'Marchandises rendues par un client',
  'Goods back to a supplier': 'Marchandises rendues à un fournisseur',
  'What you hold in each money': 'Ce que vous détenez dans chaque monnaie',
  'What the rate did': 'Ce qu\'a fait le taux',
  'Financial ratios': 'Ratios financiers',
  'Recurring bills and income, debts, investments and tax estimation':
      'Factures et revenus réguliers, dettes, placements et estimation de l\'impôt',
  'Budget planning with variance analysis':
      'Prévision budgétaire et analyse des écarts',
  'Connected accounts and balances': 'Comptes connectés et soldes',
  'Analyze household income, expenses, assets and liabilities':
      'Analyser les revenus, dépenses, biens et dettes du foyer',
  'Household budget planning with variance analysis':
      'Budget du foyer et analyse des écarts',
  'Savings groups: members, contribution cycles and payouts':
      'Groupes d\'épargne : membres, cycles de cotisation et versements',
  'Shared budget planning with variance analysis':
      'Budget partagé et analyse des écarts',
  'NPO profiles, size bands, donations and donor-grade reports':
      'Profils d\'associations, tailles, dons et rapports pour les donateurs',
  'Statement of financial position': 'État de la situation financière',
  'Statement of activities': 'État des activités',
  'Programme budget planning with variance analysis':
      'Budget des programmes et analyse des écarts',
  'That every posted entry is still what it was when it was written':
      'Que chaque écriture passée est encore telle qu\'elle a été écrite',
  'Each month so far: what came in, what went out, what stayed':
      'Chaque mois jusqu\'ici : ce qui est entré, sorti, resté',
  'The figures this Book reads, and adding your own':
      'Les chiffres que lit ce livre, et les vôtres en plus',
  'What you have made so far, against the same days before, with what you hold and what is owed':
      'Ce que vous avez gagné jusqu\'ici, comparé aux mêmes jours avant, avec ce que vous détenez et ce qui est dû',
  'Whether the ledger adds up, what is still in draft, and whether suppliers agree':
      'Si le grand livre est juste, ce qui est encore en brouillon, et si les fournisseurs sont d\'accord',
  'Tax charged on sales, tax reclaimed on purchases, and what is due':
      'La taxe facturée sur les ventes, récupérée sur les achats, et ce qui est dû',
  'Each tax as its own account: what it charged, what was taken back, and what has been paid over':
      'Chaque taxe en son compte : ce qu\'elle a facturé, ce qui a été récupéré et ce qui a été versé',
  'The money this Book deals in, and the decimal places each currency has':
      'Les monnaies de ce livre, et les décimales de chacune',
  'Each tax, its rate and account, and the day it starts applying':
      'Chaque taxe, son taux, son compte et le jour où elle s\'applique',
  'Each discount, what it takes off, who it is for, and whether it is given automatically':
      'Chaque remise, ce qu\'elle retire, à qui elle s\'adresse, et si elle est automatique',
  'Make a month final, so nothing more is posted into it':
      'Arrêter un mois, pour que plus rien n\'y soit passé',
  'Money held, owed to you, owed by you, and what you have made':
      'L\'argent détenu, ce qu\'on vous doit, ce que vous devez, et ce que vous avez gagné',
  'Your customers, how to reach them, and what each one owes':
      'Vos clients, comment les joindre, et ce que chacun doit',
  'Bill a customer, and see what is still to come in':
      'Facturer un client, et voir ce qui reste à encaisser',
  'Suppliers owed money, bills received, and what you have paid':
      'Les fournisseurs à payer, les factures reçues et ce que vous avez payé',
  'What is late, what falls due this week, and what can wait':
      'Ce qui est en retard, ce qui arrive à échéance cette semaine, et ce qui peut attendre',
  'What each account may take up, and what it actually took up':
      'Ce que chaque compte peut absorber, et ce qu\'il a réellement absorbé',
  'Vehicles, machines and equipment, and what is left of what they cost':
      'Véhicules, machines et équipements, et ce qui reste de leur coût',
  'A month of pay: what each person takes home, and what it costs':
      'Un mois de paie : ce que chacun touche, et ce que cela coûte',
  'What the business holds, and every receipt and payment':
      'Ce que détient l\'entreprise, et chaque encaissement et paiement',
  'Your business account structure':
      'La structure des comptes de votre entreprise',
  'Your own groups, such as Current assets, and their totals':
      'Vos propres groupes, comme Actifs courants, et leurs totaux',
  'Record and review double-entry transactions':
      'Saisir et revoir les écritures en partie double',
  'Account-by-account transaction history':
      'L\'historique des opérations, compte par compte',
  'Every account over a period: opening, movements, closing':
      'Chaque compte sur une période : ouverture, mouvements, clôture',
  'Match a statement against what your books hold':
      'Rapprocher un relevé de ce que contiennent vos livres',
  'Who is late, by how much, and what to send them':
      'Qui est en retard, de combien, et quoi leur envoyer',
  'Who is waiting to be paid, by how much, and how late':
      'Qui attend d\'être payé, combien, et depuis quand',
  'Period-end debit and credit totals':
      'Totaux débit et crédit en fin de période',
  'Financial position statement': 'État de la situation financière',
  'Profit and loss statement': 'Compte de résultat',
  'Where the money went, and what for': 'Où est allé l\'argent, et pour quoi',
  'Foreign balances at the closing rate, and the difference':
      'Les soldes en devises au taux de clôture, et l\'écart',
  'What the business already had and owed, stated once':
      'Ce que l\'entreprise avait et devait déjà, dit une fois',
  'A credit purchase, into inventory and payables':
      'Un achat à crédit, en stock et en dettes fournisseurs',
  'The runs your rules made, and what they posted':
      'Les passages de vos règles, et ce qu\'elles ont passé',
  'Money in or out, in your own words':
      'De l\'argent entré ou sorti, dans vos propres mots',
  'Rent, fuel, wages: paid now or still owed':
      'Loyer, carburant, salaires : payés maintenant ou encore dus',
  'A month that used something, before the bill comes':
      'Un mois qui a consommé quelque chose, avant que la facture n\'arrive',
  'Money paid now for months the business has not used':
      'De l\'argent payé maintenant pour des mois pas encore utilisés',
  'A month of use on your assets, into the books':
      'Un mois d\'usure de vos biens, dans les livres',
  'An estimate standing against what customers owe':
      'Une estimation en regard de ce que doivent les clients',
  'The year\'s profit moved to the owners\' equity':
      'Le résultat de l\'année porté aux capitaux propres',
  '1 January, or any other day': 'Le 1er janvier, ou un autre jour',
  'The rent, and anything else you pay again and again':
      'Le loyer, et tout ce que vous payez encore et encore',
  'Your time zone: when your day starts and month ends':
      'Votre fuseau horaire : quand commence votre journée et finit votre mois',
  'Where you are registered, work and keep your records':
      'Où vous êtes enregistré, où vous travaillez et où vous gardez vos registres',
  'Ethiopian, Islamic, Hebrew, Persian and more':
      'Éthiopien, musulman, hébraïque, persan et d\'autres',
  'The days you work and the holidays you keep':
      'Les jours où vous travaillez et les jours fériés que vous observez',
  'What a count found: a shortage, or stock found':
      'Ce qu\'un inventaire a trouvé : un manque, ou du stock en plus',
  'An amount out of suspense, into the account it belongs in':
      'Un montant sorti d\'attente, dans le compte auquel il appartient',
  'A return, taking the sale back and what they owe down':
      'Un retour, qui annule la vente et réduit ce qu\'il doit',
  'A return, taking the cost back out of what you owe':
      'Un retour, qui retire le coût de ce que vous devez',
  'Still owed to you, and still owed by you, money by money':
      'Ce qu\'on vous doit encore, et ce que vous devez encore, monnaie par monnaie',
  'Gains and losses from trading in another money':
      'Gains et pertes sur les opérations en devises',
  'Liquidity, solvency and profitability ratios':
      'Ratios de liquidité, de solvabilité et de rentabilité',
  'The standard you report under': 'La norme selon laquelle vous publiez',
  'Such as the IFRS for SMEs Accounting Standard, and the edition your reports name':
      'Comme la norme IFRS pour les PME, et l\'édition que citent vos états',
  'What happened, before it is posted':
      'Ce qui s\'est passé, avant d\'être comptabilisé',
  'Orders, deliveries, acceptances and money received, as they happened':
      'Commandes, livraisons, acceptations et encaissements, tels qu\'ils ont eu lieu',
  'Sales paid over time': 'Ventes payées en plusieurs fois',
  'A sale paid in instalments, what falls due when, and how its terms changed':
      'Une vente payée en plusieurs échéances, ce qui est dû et quand, et comment ses conditions ont changé',
  'Language': 'Langue',
  'The language the app is shown in. Amounts are written the way it writes them, with every digit.':
      'La langue de l\'application. Les montants sont écrits comme elle les écrit, avec tous les chiffres.',
  'Vimbai': 'Vimbai',
  'Find in this Book': 'Chercher dans ce livre',
  'Your organisations': 'Vos organisations',
  'Two-step sign-in': 'Connexion en deux étapes',
  'Change password': 'Changer le mot de passe',
  'Sign out': 'Se déconnecter',
  'Sync Offline Data': 'Synchroniser les données hors ligne',
  'Start a Book': 'Ouvrir un livre',
  'Sort books': 'Trier les livres',
  'Try again': 'Réessayer',
  'invited': 'invité',
  'Book settings': 'Réglages du livre',
  'Manage books, folders and members': 'Gérer les livres, dossiers et membres',
  'Open Books': 'Ouvrir les livres',
  'YOUR BOOKS': 'VOS LIVRES',
  'Search books by name, folder or category':
      'Chercher un livre par nom, dossier ou catégorie',
  'No books match your search': 'Aucun livre ne correspond à votre recherche',
  'No Books yet - create your first': 'Pas encore de livre : ouvrez le premier',
  'Start or select a Book to see its services.':
      'Ouvrez ou choisissez un livre pour voir ses services.',
  'Services for this Book': 'Services de ce livre',
  'Personal context': 'Contexte personnel',
  'tap to choose a Book context': 'touchez pour choisir un livre',
  'General tools:': 'Outils généraux :',
  'Personal Book': 'Livre personnel',
  'Household Book': 'Livre du foyer',
  'Group Book': 'Livre de groupe',
  'Business Book': 'Livre d\'entreprise',
  'Non-profit Book': 'Livre d\'association',
};
