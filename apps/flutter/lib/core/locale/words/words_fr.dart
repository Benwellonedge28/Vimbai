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
  'A new sale': 'Une nouvelle vente',
  'Every revision': 'Chaque révision',
  'From, such as 2027-04-01': 'À partir du, par exemple 2027-04-01',
  'How many instalments': 'Combien d\'échéances',
  'How many instalments for the rest': 'Combien d\'échéances pour le reste',
  'How many months apart': 'À combien de mois d\'intervalle',
  'Its currency, such as USD': 'Sa monnaie, par exemple USD',
  'No sale paid over time yet.': 'Pas encore de vente payée à terme.',
  'Record the change': 'Enregistrer le changement',
  'Record the terms': 'Enregistrer les conditions',
  'The first of them is due on, such as 2027-05-31':
      'La première est due le, par exemple 2027-05-31',
  'The first one is due on, such as 2027-01-31':
      'La première est due le, par exemple 2027-01-31',
  'The new price, if it changes': 'Le nouveau prix, s\'il change',
  'The price, such as 6000.00': 'Le prix, par exemple 6000.00',
  'What is sold': 'Ce qui est vendu',
  'Who buys': 'Qui achète',
  'Whose law governs it, by two letters, if the sale says':
      'Le droit applicable, en deux lettres, si la vente le précise',
  'Your number for it, such as S-1': 'Votre numéro pour elle, par exemple S-1',
  '{customer}, {price} in {count} instalments':
      '{customer}, {price} en {count} échéances',
  '{what}, sold to {customer} for {price}':
      '{what}, vendu à {customer} pour {price}',
  'Revision {number}, from {day}': 'Révision {number}, à partir du {day}',
  'caught up in the next instalment': 'rattrapé dans la prochaine échéance',
  'the difference spread over the rest': 'la différence répartie sur le reste',
  'the rest under a new plan': 'le reste selon un nouveau plan',
  'governed by the law of {place}': 'régie par le droit de {place}',
  'Due on {day}': 'Due le {day}',
  'Falls due on {day}': 'À échéance le {day}',
  'Due so far: {due}. Still to fall due: {rest}.':
      'Dû à ce jour : {due}. Reste à échoir : {rest}.',
  'Change the terms from a day': 'Changer les conditions à partir d\'un jour',
  'If some instalments are already due, how should the rest change?':
      'Si des échéances sont déjà dues, comment le reste doit-il changer ?',
  'Catch up in the next instalment': 'Rattraper dans la prochaine échéance',
  'Spread the difference over the rest': 'Répartir la différence sur le reste',
  'Pay the rest under a new plan': 'Payer le reste selon un nouveau plan',
  'Revision {number}, from {day}, recorded {recorded}: {price} in {count} instalments':
      'Révision {number}, à partir du {day}, enregistrée le {recorded} : {price} en {count} échéances',
  'A note': 'Une note',
  'As known on, such as 2027-01-15 (today if empty)':
      'Tel que connu le, par exemple 2027-01-15 (aujourd\'hui si vide)',
  'How much money, if known': 'Combien d\'argent, si connu',
  'How much of it, such as 7': 'Quelle quantité, par exemple 7',
  'In which currency, such as USD': 'Dans quelle monnaie, par exemple USD',
  'In which unit, such as each or kg':
      'Dans quelle unité, par exemple pièce ou kg',
  'Nothing written down yet.': 'Rien de noté pour l\'instant.',
  'The day it happened, such as 2027-01-08':
      'Le jour où c\'est arrivé, par exemple 2027-01-08',
  'The reference of an event it corrects, if any':
      'La référence d\'un événement qu\'il corrige, le cas échéant',
  'The sale paid over time it is under, if any':
      'La vente payée à terme dont il relève, le cas échéant',
  'What moved, such as widget': 'Ce qui a bougé, par exemple widget',
  'Who with': 'Avec qui',
  'Write down what happened': 'Noter ce qui s\'est passé',
  'Write it down': 'Le noter',
  'Your reference for it, such as D-1': 'Votre référence, par exemple D-1',
  'This event was already written down; nothing was added.':
      'Cet événement était déjà noté ; rien n\'a été ajouté.',
  'Another event has this reference. Both are kept.':
      'Un autre événement a cette référence. Les deux sont gardés.',
  'Written down. It is not posted.': 'Noté. Ce n\'est pas comptabilisé.',
  'amount not given': 'montant non indiqué',
  '{reference}, written down {day}': '{reference}, noté le {day}',
  'under sale {sale}': 'dans la vente {sale}',
  'corrects {reference}': 'corrige {reference}',
  'Order {order}: {ordered} {unit} {resource} ordered, {delivered} delivered, {accepted} accepted, {left} still to deliver.':
      'Commande {order} : {ordered} {unit} {resource} commandés, {delivered} livrés, {accepted} acceptés, {left} restant à livrer.',
  'Replaced by a correction': 'Remplacé par une correction',
  'Its name, such as Our cash basis':
      'Son nom, par exemple Notre comptabilité de caisse',
  'Its version, such as 1': 'Sa version, par exemple 1',
  'Or your own basis': 'Ou votre propre base',
  'Report under': 'Présenter selon',
  'Report under your own basis': 'Présenter selon votre propre base',
  'The edition of each year, as it applies':
      'L\'édition de chaque année, telle qu\'elle s\'applique',
  'The {edition} edition applies to years starting on or after {day}.':
      'L\'édition {edition} s\'applique aux exercices commençant le {day} ou après.',
  'Apply the {edition} edition early':
      'Appliquer l\'édition {edition} par anticipation',
  'Accept': 'Accepter',
  'Add': 'Ajouter',
  'Admin': 'Administrateur',
  'Book inbox - capture & organize records':
      'Boîte du livre : saisir et classer les pièces',
  'Bookkeeper': 'Teneur de livres',
  'Cancel': 'Annuler',
  'Folder name': 'Nom du dossier',
  'Folder name (empty = no folder)': 'Nom du dossier (vide = aucun dossier)',
  'Invite': 'Inviter',
  'Invite member': 'Inviter un membre',
  'Move': 'Déplacer',
  'New': 'Nouveau',
  'New folder': 'Nouveau dossier',
  'Remove from folder': 'Retirer du dossier',
  'Treasurer': 'Trésorier',
  'Username or email': 'Nom d\'utilisateur ou e-mail',
  'Viewer': 'Lecteur',
  'Your Books': 'Vos livres',
  'Offline - showing local books only':
      'Hors ligne : seuls les livres de cet appareil sont affichés',
  'Move "{book}"': 'Déplacer « {book} »',
  'Book unfiled': 'Livre retiré du dossier',
  'Moved to "{folder}"': 'Déplacé dans « {folder} »',
  'That Book was not moved: {reason}':
      'Ce livre n\'a pas été déplacé : {reason}',
  'Move to folder': 'Mettre dans un dossier',
  'Change folder': 'Changer de dossier',
  'That Book was not taken out of its folder: {reason}':
      'Ce livre n\'a pas été retiré de son dossier : {reason}',
  'The name they signed up with':
      'Le nom avec lequel la personne s\'est inscrite',
  'Invitation sent to {name}': 'Invitation envoyée à {name}',
  'Nobody was invited: {reason}': 'Personne n\'a été invité : {reason}',
  'That invitation was not accepted: {reason}':
      'Cette invitation n\'a pas été acceptée : {reason}',
  'Synced: pushed {pushed}, pulled {pulled}':
      'Synchronisé : {pushed} envoyés, {pulled} reçus',
  'The sync did not run: {reason}':
      'La synchronisation n\'a pas eu lieu : {reason}',
  'Sync now': 'Synchroniser',
  'New book': 'Nouveau livre',
  'ORGANIZATION BOOKS': 'LIVRES D\'ORGANISATION',
  '"{name}" is now your active Book':
      '« {name} » est maintenant votre livre actif',
  'Accept this invitation to manage the Book.':
      'Acceptez cette invitation pour gérer le livre.',
  'Active': 'Actif',
  'Book name': 'Nom du livre',
  'Change to admin (can invite others)': 'Passer administrateur (peut inviter)',
  'Change to bookkeeper (can post)':
      'Passer teneur de livres (peut comptabiliser)',
  'Change to viewer (can read)': 'Passer lecteur (peut lire)',
  'Could not change {who}: {reason}': 'Impossible de modifier {who} : {reason}',
  'Could not invite them: {reason}':
      'Impossible d\'inviter cette personne : {reason}',
  'Could not leave the Book: {reason}':
      'Impossible de quitter le livre : {reason}',
  'Could not save: {reason}': 'Impossible d\'enregistrer : {reason}',
  'Delete': 'Supprimer',
  'Delete "{name}"?': 'Supprimer « {name} » ?',
  'Delete this Book': 'Supprimer ce livre',
  'Deleted "{name}"': '« {name} » supprimé',
  'Description': 'Description',
  'Invite to "{name}"': 'Inviter dans « {name} »',
  'Invited': 'Invité',
  'Keep it': 'Le garder',
  'Leave': 'Quitter',
  'Leave "{name}"?': 'Quitter « {name} » ?',
  'Leave this Book': 'Quitter ce livre',
  'MEMBERS': 'MEMBRES',
  'Make active Book': 'En faire le livre actif',
  'Members unavailable offline': 'Membres indisponibles hors ligne',
  'Not synced just now: {reason}': 'Pas synchronisé pour l\'instant : {reason}',
  'Only an empty Book can go. Once it has postings, it stays.':
      'Seul un livre vide peut être supprimé. Dès qu\'il a des écritures, il reste.',
  'Push and pull this Book\'s entries':
      'Envoyer et recevoir les écritures de ce livre',
  'Rename': 'Renommer',
  'Rename Book': 'Renommer le livre',
  'Save': 'Enregistrer',
  'Sharing': 'Partage',
  'Stay': 'Rester',
  'Stop being in it. Entries already on this phone are kept.':
      'Ne plus en faire partie. Les écritures déjà sur ce téléphone sont gardées.',
  'Sync "{name}" now': 'Synchroniser « {name} » maintenant',
  'Synced "{name}": pushed {pushed}, pulled {pulled}':
      '« {name} » synchronisé : {pushed} envoyés, {pulled} reçus',
  'Take out of this Book': 'Retirer de ce livre',
  'This cannot be undone. A Book with postings, or with other people in it, will not be deleted.':
      'Impossible à annuler. Un livre qui a des écritures, ou d\'autres membres, ne sera pas supprimé.',
  'Use this Book everywhere in the app':
      'Utiliser ce livre partout dans l\'application',
  'What happened in this Book': 'Ce qui s\'est passé dans ce livre',
  'What is this Book for?': 'À quoi sert ce livre ?',
  'Who changed what, and when': 'Qui a changé quoi, et quand',
  'You left "{name}"': 'Vous avez quitté « {name} »',
  'You will stop seeing this Book, and nothing you post will reach it. What is already on this phone can stay.':
      'Vous ne verrez plus ce livre, et rien de ce que vous comptabilisez ne l\'atteindra. Ce qui est déjà sur ce téléphone peut rester.',
  '{tier} - you are {role}{folder}': '{tier} : vous êtes {role}{folder}',
  'Amount': 'Montant',
  'Amount must be a number, such as 250':
      'Le montant doit être un nombre, par exemple 250',
  'Annual income': 'Revenu annuel',
  'Annual rate %': 'Taux annuel %',
  'Annual rate must be a number, such as 12.5':
      'Le taux annuel doit être un nombre, par exemple 12.5',
  'Balance due: {value}': 'Solde dû : {value}',
  'Balance {balance} - pay {monthly}/mo - {left}':
      'Solde {balance} : payer {monthly} par mois, {left}',
  'this payment never pays it off': 'ce paiement ne la rembourse jamais',
  '{months} months left': '{months} mois restants',
  'Bill': 'Facture',
  'Debts': 'Dettes',
  'Deductions': 'Déductions',
  'Effective rate: {value}': 'Taux effectif : {value}',
  'Estimate': 'Estimer',
  'Estimate your annual tax': 'Estimer votre impôt annuel',
  'Estimated tax: {value}': 'Impôt estimé : {value}',
  'Frequency': 'Fréquence',
  'Income': 'Revenu',
  'Income, deductions and PAYE paid must be numbers':
      'Le revenu, les déductions et l\'impôt déjà retenu doivent être des nombres',
  'Investments': 'Placements',
  'Monthly withholding: {value}': 'Retenue mensuelle : {value}',
  'Name': 'Nom',
  'New debt': 'Nouvelle dette',
  'New investment': 'Nouveau placement',
  'New recurring transaction': 'Nouvelle opération récurrente',
  'Next due (YYYY-MM-DD)': 'Prochaine échéance (AAAA-MM-JJ)',
  'No debts tracked yet.': 'Aucune dette suivie pour l\'instant.',
  'No investments yet.': 'Pas encore de placement.',
  'No recurring transactions yet.': 'Pas encore d\'opération récurrente.',
  'PAYE already paid': 'Impôt déjà retenu',
  'Pay': 'Payer',
  'Payment - {name}': 'Paiement : {name}',
  'Portfolio: {value} (gain {gain})':
      'Portefeuille : {value} (plus-value {gain})',
  'Price must be a number, such as 12.50':
      'Le prix doit être un nombre, par exemple 12.50',
  'Price per unit': 'Prix par unité',
  'Principal': 'Capital',
  'Principal must be a number, such as 5000':
      'Le capital doit être un nombre, par exemple 5000',
  'Record': 'Enregistrer',
  'Recurring': 'Récurrent',
  'Tax': 'Impôt',
  'Taxable income: {value}': 'Revenu imposable : {value}',
  'Term (months)': 'Durée (mois)',
  'Units': 'Unités',
  'Units must be a number, such as 10':
      'Les unités doivent être un nombre, par exemple 10',
  '{units} units @ {cost} - now {price}':
      '{units} unités à {cost}, maintenant {price}',
  '{currency} {amount} - {frequency} - next {nextdue}':
      '{currency} {amount}, {frequency}, prochaine le {nextdue}',
  'Your recurring transactions': 'vos opérations récurrentes',
  'Your debts': 'vos dettes',
  'Your investments': 'vos placements',
  'weekly': 'hebdomadaire',
  'monthly': 'mensuel',
  'quarterly': 'trimestriel',
  'yearly': 'annuel',
  '{what} could not be read just now.':
      'Impossible de lire {what} pour l\'instant.',
  'Add member': 'Ajouter un membre',
  'Add members first': 'Ajoutez d\'abord des membres',
  'Advance': 'Avancer',
  'Advance cycle': 'Passer au cycle suivant',
  'Advance cycle?': 'Passer au cycle suivant ?',
  'Contribute': 'Cotiser',
  'Contribution amount': 'Montant de la cotisation',
  'Contribution amount (optional)': 'Montant de la cotisation (facultatif)',
  'Contribution recorded': 'Cotisation enregistrée',
  'Contributions': 'Cotisations',
  'Create': 'Créer',
  'Cycle {currentcycle}': 'Cycle {currentcycle}',
  'Cycle {currentcycle} - pool {totalpool} - {membercount} members - {contributionfrequency}':
      'Cycle {currentcycle}, caisse {totalpool}, {membercount} membres, {contributionfrequency}',
  'Description (optional)': 'Description (facultatif)',
  'Enter a group name and a positive contribution amount':
      'Indiquez un nom de groupe et un montant de cotisation positif',
  'Enter a member name': 'Indiquez le nom du membre',
  'Enter a positive amount': 'Indiquez un montant positif',
  'Every 2 weeks': 'Toutes les 2 semaines',
  'biweekly': 'toutes les 2 semaines',
  'Group created': 'Groupe créé',
  'Group name': 'Nom du groupe',
  'Member': 'Membre',
  'Member added': 'Membre ajouté',
  'Member name': 'Nom du membre',
  'Members': 'Membres',
  'Monthly': 'Mensuel',
  'Weekly': 'Hebdomadaire',
  'Move "{name}" from cycle {currentcycle} to cycle {nextcycle}? New contributions will count toward the new cycle.':
      'Faire passer « {name} » du cycle {currentcycle} au cycle {nextcycle} ? Les nouvelles cotisations compteront pour le nouveau cycle.',
  'New group': 'Nouveau groupe',
  'New savings group': 'Nouveau groupe d\'épargne',
  'No savings groups yet. Create your first group to start tracking contributions, cycles and payouts.':
      'Pas encore de groupe d\'épargne. Créez votre premier groupe pour suivre les cotisations, les cycles et les versements.',
  'Notes (optional)': 'Notes (facultatif)',
  'Now in cycle {currentcycle}': 'Maintenant au cycle {currentcycle}',
  'Payouts': 'Versements',
  'Phone (optional)': 'Téléphone (facultatif)',
  'Pool: {totalpool} - {membercount} members':
      'Caisse : {totalpool}, {membercount} membres',
  'Record contribution': 'Enregistrer une cotisation',
  'That contribution was not recorded: {reason}':
      'Cette cotisation n\'a pas été enregistrée : {reason}',
  'That member was not added: {reason}':
      'Ce membre n\'a pas été ajouté : {reason}',
  'That payout was not made: {reason}':
      'Ce versement n\'a pas été fait : {reason}',
  'The contribution is not an amount. Nobody was added.':
      'La cotisation n\'est pas un montant. Personne n\'a été ajouté.',
  'The group was not created: {reason}':
      'Le groupe n\'a pas été créé : {reason}',
  'contribution: {contributionamount}{phone}':
      'cotisation : {contributionamount}{phone}',
  'cycle {cyclenumber}{notes}': 'cycle {cyclenumber}{notes}',
  '{payoutamount} - cycle {cyclenumber}': '{payoutamount}, cycle {cyclenumber}',
  'Your savings groups': 'vos groupes d\'épargne',
  'This savings group': 'ce groupe d\'épargne',
  'Amount (USD)': 'Montant (USD)',
  'Annual revenue (USD, optional)':
      'Chiffre d\'affaires annuel (USD, facultatif)',
  'Annual revenue must be a number, such as 50000':
      'Le chiffre d\'affaires annuel doit être un nombre, par exemple 50000',
  'Assets: {assets}': 'Actifs : {assets}',
  'Business': 'Entreprise',
  'Close': 'Fermer',
  'Could not load organizations - are you offline?':
      'Impossible de charger les organisations. Êtes-vous hors ligne ?',
  'Creditors (owed)': 'Créanciers (dû)',
  'Customer': 'Client',
  'Donor name': 'Nom du donateur',
  'Financial position': 'Situation financière',
  'Liabilities: {liabilities}': 'Passifs : {liabilities}',
  'Net assets: {netassets}': 'Actifs nets : {netassets}',
  'New organization': 'Nouvelle organisation',
  'No organizations yet. Create one for your spaza shop, company, trust, church or NGO - Vimbai scales from a sole trader to a national federation.':
      'Aucune organisation pour l\'instant. Créez-en une pour votre boutique, votre société, votre fondation, votre église ou votre ONG. Vimbai convient aussi bien à un commerçant seul qu\'à une fédération nationale.',
  'No shareholders yet.': 'Aucun actionnaire pour l\'instant.',
  'Non-profit': 'Association à but non lucratif',
  'Nothing owed to vendors.': 'Rien n\'est dû aux fournisseurs.',
  'Organization name': 'Nom de l\'organisation',
  'Partnership': 'Société de personnes',
  'Private company': 'Société privée',
  'Public company (PLC)': 'Société anonyme cotée',
  'Purchase recorded - it is now owed to the vendor':
      'Achat enregistré. Il est maintenant dû au fournisseur.',
  'Receipt {receiptno} issued': 'Reçu {receiptno} émis',
  'Record donation': 'Enregistrer un don',
  'Record purchase': 'Enregistrer un achat',
  'Record purchase (on credit)': 'Enregistrer un achat (à crédit)',
  'Record revenue': 'Enregistrer un revenu',
  'Record sale': 'Enregistrer une vente',
  'Shareholders': 'Actionnaires',
  'That donation was not recorded: {reason}':
      'Ce don n\'a pas été enregistré : {reason}',
  'That purchase was not recorded: {reason}':
      'Cet achat n\'a pas été enregistré : {reason}',
  'That sale was not recorded: {reason}':
      'Cette vente n\'a pas été enregistrée : {reason}',
  'That was not created: {reason}': 'Rien n\'a été créé : {reason}',
  'The creditors could not be read just now: {reason}':
      'Les créanciers n\'ont pas pu être lus pour l\'instant : {reason}',
  'The reports could not be read just now: {reason}':
      'Les rapports n\'ont pas pu être lus pour l\'instant : {reason}',
  'The shareholders could not be read just now: {reason}':
      'Les actionnaires n\'ont pas pu être lus pour l\'instant : {reason}',
  'Total net: {totalnet}': 'Total net : {totalnet}',
  'Total owed: {totalowed} USD': 'Total dû : {totalowed} USD',
  'Vendor name': 'Nom du fournisseur',
  'View reports': 'Voir les rapports',
  'What was bought': 'Ce qui a été acheté',
  '{fund}: net {net}': '{fund} : net {net}',
  '{name} - creditors': '{name}, créanciers',
  '{name} - reports': '{name}, rapports',
  '{name} - shareholders': '{name}, actionnaires',
  '{name}: {shares} shares ({amountpaid} paid in). Investor verify code: {verifycode}':
      '{name} : {shares} actions ({amountpaid} versés). Code de vérification de l\'investisseur : {verifycode}',
  '{size} ({kind}), revenue {revenue} USD':
      '{size} ({kind}), chiffre d\'affaires {revenue} USD',
  '{vendor}: owed {owed} USD': '{vendor} : dû {owed} USD',
  'not issued': 'non émis',
  'non-profit': 'à but non lucratif',
  'business': 'entreprise',
  'partnership': 'société de personnes',
  'private company': 'société privée',
  'public company (PLC)': 'société anonyme cotée',
  'Sole trader': 'Commerçant seul',
  'Small (community trust / business)':
      'Petite (fondation locale ou entreprise)',
  'Medium (single office)': 'Moyenne (un seul bureau)',
  'Large (multi-branch)': 'Grande (plusieurs agences)',
  'Extra-large (federation / group)': 'Très grande (fédération ou groupe)',
  'As 2026-01. Its own month is the first share.':
      'Sous la forme 2026-01. Ce mois-là prend la première part.',
  'Cash entries': 'Écritures de caisse',
  'Cash entry {cashentryid}': 'Écriture de caisse {cashentryid}',
  'Confirm restoration': 'Confirmer la restauration',
  'Confirm the schedule against the original payment documents. Vimbai will add the register row using the existing journal and cash entry.':
      'Vérifiez l\'échéancier avec les pièces de paiement d\'origine. Vimbai ajoutera la ligne du registre à partir de l\'écriture de journal et de l\'écriture de caisse existantes.',
  'Draft total · {total}': 'Total provisoire · {total}',
  'Every month of it has been used up.': 'Tous ses mois ont été utilisés.',
  'How many months it covers': 'Combien de mois il couvre',
  'Journal {journalentryid}': 'Journal {journalentryid}',
  'Journal {journalid}': 'Journal {journalid}',
  'Money already paid for something used over several months is not one month\'s cost. It is kept as something the business still has, and each month takes its share out of it.':
      'L\'argent déjà payé pour quelque chose utilisé sur plusieurs mois n\'est pas la charge d\'un seul mois. Il reste un bien de l\'entreprise, et chaque mois en prend sa part.',
  'Monthly release history': 'Historique des parts mensuelles',
  'Nothing has been paid up front yet. Anything recorded here appears until its months are used up.':
      'Rien n\'a encore été payé d\'avance. Ce qui est enregistré ici reste affiché jusqu\'à ce que ses mois soient utilisés.',
  'Optional: insurance, rent in advance, a licence.':
      'Facultatif : une assurance, un loyer d\'avance, une licence.',
  'Original expense account': 'Compte de charge d\'origine',
  'Original months of cover': 'Mois couverts à l\'origine',
  'Original start month': 'Mois de début d\'origine',
  'Paid from': 'Payé depuis',
  'Paid from {name}': 'Payé depuis {name}',
  'Possible cash entry {cashcandidateid}':
      'Écriture de caisse possible {cashcandidateid}',
  'Preview register': 'Aperçu du registre',
  'Preview register · {reference}': 'Aperçu du registre · {reference}',
  'Restore register': 'Restaurer le registre',
  'Restore this register?': 'Restaurer ce registre ?',
  'Review the original journal and cash entry before releasing another month.':
      'Vérifiez l\'écriture de journal et l\'écriture de caisse d\'origine avant de passer un autre mois.',
  'Some months need journal review before they can be confirmed.':
      'Certains mois doivent être vérifiés dans le journal avant d\'être confirmés.',
  'Still to be used': 'Reste à utiliser',
  'The account the money sits in': 'Le compte où se trouve l\'argent',
  'The cost each month takes its share into.':
      'La charge dans laquelle chaque mois prend sa part.',
  'The ledger credits this one; the cash book moves the other.':
      'Le grand livre crédite celui-ci ; le livre de caisse fait bouger l\'autre.',
  'The month the cover starts': 'Le mois où la couverture commence',
  'The policy number, or whatever you would call it.':
      'Le numéro de police, ou le nom que vous lui donnez.',
  'Unregistered prepayments': 'Paiements d\'avance non enregistrés',
  'Use the original payment documents to confirm the schedule.':
      'Utilisez les pièces de paiement d\'origine pour confirmer l\'échéancier.',
  'Use up {nextmonth} · {nextamount}': 'Utiliser {nextmonth} · {nextamount}',
  'What it becomes as it is used':
      'Ce qu\'il devient à mesure qu\'il est utilisé',
  'What it was for': 'À quoi il servait',
  'What was paid': 'Ce qui a été payé',
  'Your reference': 'Votre référence',
  '{stilltouse} still to be used of {total} paid, over {months} months from {coversfrom}.':
      '{stilltouse} reste à utiliser sur {total} payés, sur {months} mois à partir de {coversfrom}.',
  'Choose the cost': 'Choisir la charge',
  'Recording...': 'Enregistrement…',
  'Record what was paid': 'Enregistrer ce qui a été payé',
  'No cash-only prepayment candidates found.':
      'Aucun paiement d\'avance trouvé dans la seule caisse.',
  'No unregistered prepayment journals found.':
      'Aucune écriture de paiement d\'avance non enregistrée trouvée.',
  'Scanning cash book': 'Lecture du livre de caisse',
  'Scanning journal': 'Lecture du journal',
  'Scan next page': 'Lire la page suivante',
  'Scan cash book': 'Lire le livre de caisse',
  'Scan journal': 'Lire le journal',
  'Checking evidence': 'Vérification des preuves',
  'Check evidence': 'Vérifier les preuves',
  'Verified': 'Vérifié',
  'Verified from journal history':
      'Vérifié à partir de l\'historique du journal',
  'Needs journal review': 'À vérifier dans le journal',
  'All': 'Tout',
  'Capture': 'Saisir',
  'Continuous scan': 'Numérisation continue',
  'Discard': 'Écarter',
  'Discard record?': 'Écarter cette pièce ?',
  'Done': 'Terminé',
  'Errors': 'Erreurs',
  'Extracted fields': 'Champs extraits',
  'Extracted text': 'Texte extrait',
  'Incomplete': 'Incomplet',
  'Keep': 'Garder',
  'Keep photographing pages until done':
      'Continuez à photographier les pages jusqu\'à la fin',
  'Multiple pages or a bulky record':
      'Plusieurs pages ou une pièce volumineuse',
  'New note': 'Nouvelle note',
  'Not discarded: {reason}': 'Non écarté : {reason}',
  'Not organized into the Book: {reason}':
      'Non classé dans le livre : {reason}',
  'Organize into Book': 'Classer dans le livre',
  'Organized': 'Classé',
  'Posted to the Book from that record':
      'Passé au livre à partir de cette pièce',
  'Quick note for Vimbai to organize': 'Note rapide à classer par Vimbai',
  'Receipt, invoice, statement page...': 'Reçu, facture, page de relevé…',
  'Record a video': 'Filmer une vidéo',
  'Saved to this Book\'s inbox. Nothing has read it yet.':
      'Enregistré dans la boîte de ce livre. Rien ne l\'a encore lu.',
  'Scan next': 'Numériser la suivante',
  'Status: {value}': 'État : {value}',
  'Suggested record': 'Pièce proposée',
  'Take a photo': 'Prendre une photo',
  'That page was not captured: {reason}':
      'Cette page n\'a pas été saisie : {reason}',
  'That was not captured: {reason}': 'Rien n\'a été saisi : {reason}',
  'This captured record will be removed from the Book inbox.':
      'Cette pièce sera retirée de la boîte du livre.',
  'Transcribed text': 'Texte transcrit',
  'Type a note': 'Écrire une note',
  'e.g. Paid school fees 200 USD': 'par ex. Frais de scolarité payés 200 USD',
  '{count} page(s) saved to this Book\'s inbox.':
      '{count} page(s) enregistrée(s) dans la boîte de ce livre.',
  '{pendingsync} record(s) saved offline - will sync when online':
      '{pendingsync} pièce(s) enregistrée(s) hors ligne, synchronisée(s) au retour de la connexion',
  '{scanned} page(s) captured so far. Scan another page?':
      '{scanned} page(s) saisie(s) jusqu\'ici. Numériser une autre page ?',
  'Photo capture': 'Photo',
  'Video capture': 'Vidéo',
  'Voice note': 'Note vocale',
  'Document': 'Document',
  'Typed note': 'Note écrite',
  'Received': 'Reçu',
  'Processing': 'En cours',
  'AI extracted': 'Extrait par l\'IA',
  'Needs review': 'À vérifier',
  'Corrected': 'Corrigé',
  'Failed': 'Échec',
  '{name} inbox': 'Boîte de {name}',
  'Book inbox': 'Boîte du livre',
  'This Book\'s inbox': 'La boîte de ce livre',
  'No records waiting. Capture anything with the camera and it waits here until you accept it into the Book.':
      'Aucune pièce en attente. Saisissez n\'importe quoi avec l\'appareil photo : elle attend ici jusqu\'à ce que vous l\'acceptiez dans le livre.',
  'Nothing here yet.': 'Rien ici pour l\'instant.',
  'Add one': 'En ajouter une',
  'Always the last day of the month': 'Toujours le dernier jour du mois',
  'Due {day}': 'À passer le {day}',
  'Into {into}, from {from}': 'Vers {into}, depuis {from}',
  'It does not come back any more, and what still waits is not posted. What is in the books stays there.':
      'Elle ne revient plus, et ce qui attend encore n\'est pas passé. Ce qui est déjà dans les livres y reste.',
  'It has no last day': 'Elle n\'a pas de dernier jour',
  'Leave the next one out': 'Sauter la prochaine',
  'Leave this one out': 'Sauter celle-ci',
  'Nothing yet.': 'Rien pour l\'instant.',
  'Post what is due': 'Passer ce qui est dû',
  'Rent': 'Loyer',
  'Stop': 'Arrêter',
  'Stop it': 'L\'arrêter',
  'Stop {description}?': 'Arrêter {description} ?',
  'Stopped': 'Arrêtée',
  'This day is past. Everything from then until today will be due at once.':
      'Ce jour est passé. Tout ce qui court de ce jour à aujourd\'hui sera dû d\'un coup.',
  'What comes back': 'Ce qui revient',
  'What it is for': 'À quoi elle sert',
  'Write down once what comes back, such as the rent. Vimbai posts it on its day.':
      'Notez une fois ce qui revient, comme le loyer. Vimbai le passe le bon jour.',
  '{posted} in the books': '{posted} dans les livres',
  'It does not come again.': 'Elle ne revient plus.',
  'Next on {day}': 'Prochaine le {day}',
  'Choose an account': 'Choisir un compte',
  'No last day': 'Pas de dernier jour',
  'How often': 'À quelle fréquence',
  'On a day you do not work': 'Un jour où vous ne travaillez pas',
  'Post it on that day all the same': 'La passer ce jour-là quand même',
  'Post it on the next working day': 'La passer le jour ouvré suivant',
  'Post it on the working day before': 'La passer le jour ouvré précédent',
  'Every day': 'Chaque jour',
  'Every week': 'Chaque semaine',
  'Every two weeks': 'Toutes les deux semaines',
  'Every month': 'Chaque mois',
  'Every three months': 'Tous les trois mois',
  'Every six months': 'Tous les six mois',
  'Every year': 'Chaque année',
  'Say what it is for.': 'Dites à quoi elle sert.',
  'Write the amount, like 750.00.': 'Écrivez le montant, par exemple 750.00.',
  'Choose both accounts.': 'Choisissez les deux comptes.',
  'Choose two different accounts.': 'Choisissez deux comptes différents.',
  'The last day comes before the first.':
      'Le dernier jour vient avant le premier.',
  'Add a figure you watch, and it appears on How am I doing.':
      'Ajoutez un chiffre que vous suivez, et il apparaît dans Où en suis-je.',
  'Add a measure': 'Ajouter une mesure',
  'Add it': 'L\'ajouter',
  'As it stands at the end, not what moved':
      'Tel qu\'il est à la fin, pas ce qui a bougé',
  'Leave it': 'La garder',
  'Marketing spend': 'Dépenses de marketing',
  'Only the money accounts': 'Seulement les comptes d\'argent',
  'Show it first': 'L\'afficher en premier',
  'Stop measuring it': 'Ne plus la mesurer',
  'Stop measuring {label}': 'Ne plus mesurer {label}',
  'Stop measuring {label}?': 'Ne plus mesurer {label} ?',
  'The figure leaves the screens. Nothing it counted is changed: the accounts and entries behind it stay exactly as they are.':
      'Le chiffre quitte les écrans. Rien de ce qu\'il comptait ne change : les comptes et les écritures derrière lui restent tels quels.',
  'These are the figures this Book reads. Each one is a row, so adding or dropping one changes no code.':
      'Voici les chiffres que lit ce livre. Chacun est une ligne, donc en ajouter ou en retirer un ne change aucun code.',
  'This Book measures nothing yet.': 'Ce livre ne mesure rien pour l\'instant.',
  'What it counts': 'Ce qu\'elle compte',
  'What it is called': 'Son nom',
  'Which accounts': 'Quels comptes',
  'Which documents': 'Quelles pièces',
  'Which entries': 'Quelles écritures',
  'not yet posted': 'pas encore passées',
  'What this Book measures': 'Ce que mesure ce livre',
  'What its accounts held at the end': 'Ce que ses comptes détenaient à la fin',
  'What its accounts moved over the period':
      'Ce que ses comptes ont bougé sur la période',
  'What money its accounts held at the end':
      'L\'argent que ses comptes détenaient à la fin',
  'What money its accounts moved over the period':
      'L\'argent que ses comptes ont bougé sur la période',
  'What its {named} accounts held at the end':
      'Ce que ses comptes {named} détenaient à la fin',
  'What its {named} accounts moved over the period':
      'Ce que ses comptes {named} ont bougé sur la période',
  'What money its {named} accounts held at the end':
      'L\'argent que ses comptes {named} détenaient à la fin',
  'What money its {named} accounts moved over the period':
      'L\'argent que ses comptes {named} ont bougé sur la période',
  'What is still owed on purchases': 'Ce qui reste dû sur les achats',
  'What is still owed on sales': 'Ce qui reste dû sur les ventes',
  'What tax is set aside': 'L\'impôt mis de côté',
  'How many entries are posted': 'Combien d\'écritures sont passées',
  'How many entries are not yet posted':
      'Combien d\'écritures ne sont pas encore passées',
  'One measure less others': 'Une mesure moins d\'autres',
  '{from}, on its own': '{from}, seule',
  '{from} less {minus}': '{from} moins {minus}',
  'One measure as a share of another': 'Une mesure en part d\'une autre',
  '{of} as a share of {over}': '{of} en part de {over}',
  'A figure this Book reads': 'Un chiffre que lit ce livre',
  'Worked out from {source}': 'Calculé à partir de {source}',
  '{said}. Shown first.': '{said}. Affiché en premier.',
  'What accounts of one kind moved, or held':
      'Ce que des comptes d\'un même type ont bougé ou détenu',
  'What is still owed on sales or purchases':
      'Ce qui reste dû sur les ventes ou les achats',
  'How many entries are in a state': 'Combien d\'écritures sont dans un état',
  'One measure less another': 'Une mesure moins une autre',
  'The measure to take a share of': 'La mesure dont on prend une part',
  'The measure to start from': 'La mesure de départ',
  'The measure it is a share of': 'La mesure dont elle est une part',
  'The measure to take away': 'La mesure à retirer',
  'Say what the measure is called.': 'Dites comment s\'appelle la mesure.',
  'This Book measures nothing yet, so there is nothing to work from. Add a plain measure first.':
      'Ce livre ne mesure rien pour l\'instant, il n\'y a donc rien sur quoi s\'appuyer. Ajoutez d\'abord une mesure simple.',
  'Employing people cost {cost} once the employer\'s own {employer} is counted. The wages sit in account {wagesaccount}, what is held for others in {deductionsaccount}, and what the staff are owed in {netaccount}.':
      'Employer du personnel a coûté {cost} une fois compté l\'apport de l\'employeur, {employer}. Les salaires sont dans le compte {wagesaccount}, ce qui est retenu pour d\'autres dans {deductionsaccount}, et ce qui est dû au personnel dans {netaccount}.',
  'What comes off everybody\'s pay, such as pension or social security, and what the business pays on top. Nothing is taken off unless you enter it here or under a person, so check the rates you use.':
      'Ce qui est retenu sur la paie de tous, comme la retraite ou la sécurité sociale, et ce que l\'entreprise paie en plus. Rien n\'est retenu si vous ne le saisissez pas ici ou pour une personne, alors vérifiez les taux que vous utilisez.',
  '1 person': '1 personne',
  '{count} people': '{count} personnes',
  'Add at least one person and what they are paid, then work out the run.':
      'Ajoutez au moins une personne et ce qu\'elle gagne, puis calculez la paie.',
  'Also: {name}, {size}. {kind}.': 'Aussi : {name}, {size}. {kind}.',
  'An extra payment': 'Un paiement en plus',
  'Another line for everybody': 'Une autre ligne pour tous',
  'Another person': 'Une autre personne',
  'Cancel this run': 'Annuler cette paie',
  'Dated the last day of {period}. No money moves: the wages that were paid belong in the cash book.':
      'Daté du dernier jour de {period}. Aucun argent ne bouge : les salaires versés vont dans le livre de caisse.',
  'For everybody': 'Pour tous',
  'For people already paid for this month, such as a bonus':
      'Pour des personnes déjà payées ce mois-ci, comme une prime',
  'Give {what} either a percentage or an amount, and not both.':
      'Donnez à {what} soit un pourcentage, soit un montant, pas les deux.',
  'Gross pay, and what comes off this person alone. An amount here takes the place of a line of the same name for everybody, so enter 0 for somebody who does not pay it.':
      'Salaire brut, et ce qui est retenu pour cette seule personne. Un montant ici remplace la ligne de même nom pour tous, alors saisissez 0 pour quelqu\'un qui ne la paie pas.',
  'Gross {gross}, {withheld} off, takes home {net}':
      'Brut {gross}, {withheld} retenus, net {net}',
  'In the books': 'Dans les livres',
  'Month': 'Mois',
  'Not now': 'Pas maintenant',
  'One of the lines for everybody has no name.':
      'Une des lignes pour tous n\'a pas de nom.',
  'One of the people on this run has no name.':
      'Une des personnes de cette paie n\'a pas de nom.',
  'Post it to the books': 'La passer dans les livres',
  'Post it': 'La passer',
  'Post the wages for {period}': 'Passer les salaires de {period}',
  'Remove': 'Retirer',
  'Say what {who} is paid, or clear their row.':
      'Dites ce que gagne {who}, ou videz sa ligne.',
  'Say which month this payroll is for, as 2026-11.':
      'Dites pour quel mois est cette paie, sous la forme 2026-11.',
  'Start another run': 'Commencer une autre paie',
  'Start from {monthbefore}': 'Partir de {monthbefore}',
  'The books now say': 'Les livres indiquent maintenant',
  'The pay runs of {month} could not be read: {reason}':
      'Les paies de {month} n\'ont pas pu être lues : {reason}',
  'The payroll for {period} is in the books.':
      'La paie de {period} est dans les livres.',
  'The payroll period, as 2026-11': 'La période de paie, sous la forme 2026-11',
  'The work cost {cost}: {gross} of wages and {employer} the business adds on top. {net} is owed to the staff, and {held} is held for the tax authority, the pension fund and anybody else it is owed to.':
      'Le travail a coûté {cost} : {gross} de salaires et {employer} que l\'entreprise ajoute. {net} est dû au personnel, et {held} est retenu pour l\'administration fiscale, la caisse de retraite et toute autre personne à qui il est dû.',
  'There is no pay run for {month} to start from.':
      'Il n\'y a pas de paie pour {month} dont partir.',
  'These figures do not add up, so they will not be posted.':
      'Ces chiffres ne s\'additionnent pas, ils ne seront donc pas passés.',
  'This approves the run and puts it into the books. No money moves. Reference {reference}; once it is in the books it cannot be edited.':
      'Cela approuve la paie et la passe dans les livres. Aucun argent ne bouge. Référence {reference} ; une fois dans les livres, elle ne peut plus être modifiée.',
  'This payroll costs {cost} {currency}': 'Cette paie coûte {cost} {currency}',
  'What each person gets': 'Ce que reçoit chaque personne',
  'What it does': 'Ce qu\'elle fait',
  'What this posts': 'Ce que cela passe',
  'Who is paid': 'Qui est payé',
  'Work it out again': 'La recalculer',
  'Work out the run': 'Calculer la paie',
  'You have changed something since. Work the run out again before it goes into the books.':
      'Vous avez changé quelque chose depuis. Recalculez la paie avant qu\'elle n\'entre dans les livres.',
  'approved, not in the books yet': 'approuvée, pas encore dans les livres',
  'being put into the books': 'en cours de passage dans les livres',
  'cancelled': 'annulée',
  'in the books': 'dans les livres',
  'worked out, not approved': 'calculée, non approuvée',
  '{percent}% of gross pay': '{percent} % du salaire brut',
  '{period} · reference {reference}, dated {entrydate}. Gross wages {gross}, {withheld} withheld, {owed} owed to staff.':
      '{period} · référence {reference}, datée du {entrydate}. Salaires bruts {gross}, {withheld} retenus, {owed} dus au personnel.',
  '{reference}: {state}. {people}, {period}.':
      '{reference} : {state}. {people}, {period}.',
  '{state} · {people} · costs {cost}': '{state} · {people} · coûte {cost}',
  'Percent of gross pay': 'Pourcentage du salaire brut',
  'On no more pay than (if there is a limit)':
      'Sur une paie de pas plus de (s\'il y a un plafond)',
  'Or a fixed amount': 'Ou un montant fixe',
  'Gross pay': 'Salaire brut',
  'Income tax (if any)': 'Impôt sur le revenu (le cas échéant)',
  'Medical aid (if any)': 'Assurance maladie (le cas échéant)',
  'Other deductions (if any)': 'Autres retenues (le cas échéant)',
  'Net pay out': 'Net versé',
  'Paid by the business on top': 'Payé en plus par l\'entreprise',
  'Cost to the business': 'Coût pour l\'entreprise',
  'Added to pay': 'Ajouté à la paie',
  'Taken off: income tax': 'Retenu : impôt sur le revenu',
  'Taken off: social security': 'Retenu : sécurité sociale',
  'Taken off: pension': 'Retenu : retraite',
  'Taken off: medical aid': 'Retenu : assurance maladie',
  'Taken off: something else': 'Retenu : autre chose',
  'pay': 'la paie',
  'income tax': 'l\'impôt sur le revenu',
  'medical aid': 'l\'assurance maladie',
  'other deductions': 'les autres retenues',
  'percentage': 'le pourcentage',
  'amount': 'le montant',
  'ceiling': 'le plafond',
  '{who}\'s {what} cannot be less than nothing.':
      'Pour {who}, {what} ne peut pas être inférieur à zéro.',
  '{who}\'s {what} is not an amount: "{text}".':
      'Pour {who}, {what} n\'est pas un montant : « {text} ».',
  'What one unit of that money is worth in the Book\'s money. Needed whenever a money is named.':
      'Ce que vaut une unité de cette monnaie dans la monnaie du livre. Nécessaire dès qu\'une monnaie est indiquée.',
  'A code such as USD. Leave empty when the customer pays in the money this Book keeps.':
      'Un code comme USD. Laissez vide si le client paie dans la monnaie de ce livre.',
  'A one-off discount': 'Une remise ponctuelle',
  'Add a line': 'Ajouter une ligne',
  'An invoice bills a customer for what you sold them. Raising one here does not post to the ledger: the entry that records the sale is still yours to make in Journal entries.':
      'Une facture réclame au client ce que vous lui avez vendu. En émettre une ici ne passe rien au grand livre : l\'écriture qui enregistre la vente reste à faire par vous dans Écritures de journal.',
  'Billed in another money': 'Facturé dans une autre monnaie',
  'Customer name': 'Nom du client',
  'Discount': 'Remise',
  'Due on a day you do not work: {why}.':
      'Échéance un jour où vous ne travaillez pas : {why}.',
  'How the Book will name this invoice':
      'Comment le livre nommera cette facture',
  'Invoice number': 'Numéro de facture',
  'Lines': 'Lignes',
  'No invoices raised yet': 'Aucune facture émise pour l\'instant',
  'Off the total, before tax. Leave empty for none.':
      'Sur le total, avant taxes. Laissez vide s\'il n\'y en a pas.',
  'Quantity': 'Quantité',
  'Raise an invoice': 'Émettre une facture',
  'Remove this line': 'Retirer cette ligne',
  'The rate': 'Le taux',
  'This Book has no customers yet, so name the first one here.':
      'Ce livre n\'a pas encore de clients : nommez le premier ici.',
  'Total': 'Total',
  'Unit price': 'Prix unitaire',
  'What was sold': 'Ce qui a été vendu',
  'Who owes what': 'Qui doit quoi',
  'Nothing is owing on this Book\'s invoices.':
      'Rien n\'est dû sur les factures de ce livre.',
  'Choose a customer, or name a new one.':
      'Choisissez un client, ou nommez-en un nouveau.',
  'Give at least one line a description, a quantity and a price.':
      'Donnez à au moins une ligne une description, une quantité et un prix.',
  'Make it {day}': 'La mettre au {day}',
  'Payment due {day}': 'À payer le {day}',
  'Raise it': 'L\'émettre',
  'Raised {day}': 'Émise le {day}',
  'Raising…': 'Émission…',
  'The due date cannot be before the invoice date.':
      'L\'échéance ne peut pas précéder la date de la facture.',
  'The invoices': 'Les factures',
  '{invoicenumber} raised for {total}': '{invoicenumber} émise pour {total}',
  '{owing} still to come in across {count} invoices.':
      '{owing} restent à encaisser sur {count} factures.',
  '{owing} still to come in on 1 invoice.':
      '{owing} restent à encaisser sur 1 facture.',
  '{reading} The engine gives this without being asked.':
      '{reading} Le moteur l\'accorde sans qu\'on le demande.',
  'Add a day': 'Ajouter un jour',
  'Add a holiday': 'Ajouter un jour férié',
  'An expected day can still be a day or two earlier or later. Once it is announced, add it under the same name as one day only.':
      'Un jour prévu peut encore avancer ou reculer d\'un jour ou deux. Une fois annoncé, ajoutez-le sous le même nom comme un jour unique.',
  'Days after it': 'Jours après',
  'Days you open all the same': 'Jours où vous ouvrez quand même',
  'Holidays in {year}': 'Jours fériés en {year}',
  'Holidays you keep': 'Jours fériés que vous observez',
  'It holds from today on. Days before keep theirs.':
      'Cela vaut à partir d\'aujourd\'hui. Les jours d\'avant gardent les leurs.',
  'Its name': 'Son nom',
  'Keep these days': 'Garder ces jours',
  'None.': 'Aucun.',
  'Say which days you work to see their dates.':
      'Dites quels jours vous travaillez pour voir leurs dates.',
  'Such as a Saturday for counting stock.':
      'Par exemple un samedi pour compter le stock.',
  'Take {words} away': 'Retirer {words}',
  'The days you work': 'Les jours où vous travaillez',
  'The next year': 'L\'année suivante',
  'The year before': 'L\'année précédente',
  'You have not said yet which days you work.':
      'Vous n\'avez pas encore dit quels jours vous travaillez.',
  'A day you open although it is closed':
      'Un jour où vous ouvrez bien qu\'il soit chômé',
  'The same date every year': 'La même date chaque année',
  'A weekday of a month': 'Un jour de la semaine d\'un mois',
  'So many days from Easter': 'Tant de jours après Pâques',
  'A day of another calendar, such as Eid':
      'Un jour d\'un autre calendrier, comme l\'Aïd',
  'One day only': 'Un seul jour',
  'Nothing more happens': 'Rien de plus ne se passe',
  'From a Sunday it moves to the next working day':
      'Un dimanche, il passe au jour ouvré suivant',
  'It moves to the next working day': 'Il passe au jour ouvré suivant',
  'It moves to the nearest working day':
      'Il passe au jour ouvré le plus proche',
  'When it is': 'Quand c\'est',
  'Which one': 'Lequel',
  'The first': 'Le premier',
  'The second': 'Le deuxième',
  'The third': 'Le troisième',
  'The fourth': 'Le quatrième',
  'The last': 'Le dernier',
  'Weekday': 'Jour de la semaine',
  'Day': 'Jour',
  'Which Easter': 'Quelle Pâques',
  'Western churches': 'Églises d\'Occident',
  'Orthodox churches': 'Églises orthodoxes',
  'Which calendar': 'Quel calendrier',
  'Month of the {calendar} calendar': 'Mois du calendrier {calendar}',
  'Day of that month': 'Jour de ce mois',
  'Good Friday is -2 and Easter Monday is 1':
      'Le Vendredi saint est -2 et le lundi de Pâques est 1',
  '0 is the day itself and 1 is the day after':
      '0 est le jour même et 1 le lendemain',
  'When it is on a day you do not work':
      'Quand il tombe un jour où vous ne travaillez pas',
  'Monday': 'Lundi',
  'Tuesday': 'Mardi',
  'Wednesday': 'Mercredi',
  'Thursday': 'Jeudi',
  'Friday': 'Vendredi',
  'Saturday': 'Samedi',
  'Sunday': 'Dimanche',
  'January': 'Janvier',
  'February': 'Février',
  'March': 'Mars',
  'April': 'Avril',
  'May': 'Mai',
  'June': 'Juin',
  'July': 'Juillet',
  'August': 'Août',
  'September': 'Septembre',
  'October': 'Octobre',
  'November': 'Novembre',
  'December': 'Décembre',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the receipt showed.':
      'Ce que vaut un {currency} dans la monnaie de ce livre. Le moteur convertit à ce taux et garde ce que montrait le reçu.',
  'Rent, fuel, airtime, wages, bank charges: the costs of being open that are not stock and not a supplier\'s bill.':
      'Loyer, carburant, crédit téléphonique, salaires, frais bancaires : les frais de fonctionnement qui ne sont ni du stock ni une facture fournisseur.',
  'This Book\'s own money': 'La monnaie de ce livre',
  'A few words for whoever reads the ledger.':
      'Quelques mots pour qui lira le grand livre.',
  'Change': 'Modifier',
  'Comes out of what was spent rather than being added to it, so the same amount is reclaimed as was charged.':
      'Est compris dans ce qui a été dépensé plutôt qu\'ajouté, pour que l\'on récupère le même montant que celui facturé.',
  'Has it been paid?': 'A-t-elle été payée ?',
  'Not paid yet: it is owed': 'Pas encore payée : elle est due',
  'Notes (if any)': 'Notes (le cas échéant)',
  'Paid moves the account it left. Not yet paid is owed instead, and touches no cash.':
      'Payée, elle fait bouger le compte d\'où l\'argent est sorti. Pas encore payée, elle est due et ne touche aucune caisse.',
  'Rate on the day it was spent': 'Taux le jour de la dépense',
  'Spent on': 'Dépensé le',
  'Tax inside that figure (if any)':
      'Taxe comprise dans ce chiffre (le cas échéant)',
  'The account that money sits in': 'Le compte où se trouve cet argent',
  'The chart of accounts could not be read, so the accounts to choose from are not here: {readerror}':
      'Le plan comptable n\'a pas pu être lu, les comptes à choisir ne sont donc pas là : {readerror}',
  'The figure on the receipt, tax included.':
      'Le chiffre du reçu, taxes comprises.',
  'The landlord, the filling station, the bank.':
      'Le propriétaire, la station-service, la banque.',
  'The receipt or voucher number, so it cannot be entered twice.':
      'Le numéro du reçu ou du bon, pour qu\'il ne puisse pas être saisi deux fois.',
  'What it was for (if any)': 'À quoi elle a servi (le cas échéant)',
  'What the cost was': 'Quelle était la charge',
  'What the ledger credits when the money leaves.':
      'Ce que le grand livre crédite quand l\'argent sort.',
  'What this will write': 'Ce que cela écrira',
  'What was spent': 'Ce qui a été dépensé',
  'Where this expense lands in the accounts.':
      'Où cette dépense arrive dans les comptes.',
  'Which money it was spent in': 'Dans quelle monnaie elle a été dépensée',
  'Which tax account': 'Quel compte de taxe',
  'Who it was paid to (if any)': 'À qui elle a été payée (le cas échéant)',
  'Your reference for this expense': 'Votre référence pour cette dépense',
  'Say what one {currency} is worth in this Book\'s money, so the cost is carried at a figure the books can use.':
      'Dites ce que vaut un {currency} dans la monnaie de ce livre, pour que la charge soit portée à un chiffre utilisable par les livres.',
  'This Book has more than one account for tax, so say which one this cost\'s tax belongs in.':
      'Ce livre a plus d\'un compte de taxe : dites auquel appartient la taxe de cette charge.',
  'Give the expense a reference of your own, so the same one cannot be recorded twice.':
      'Donnez à la dépense votre propre référence, pour qu\'elle ne puisse pas être enregistrée deux fois.',
  'Record the expense': 'Enregistrer la dépense',
  'Say what was actually spent, which is the figure on the receipt.':
      'Dites ce qui a vraiment été dépensé, c\'est-à-dire le chiffre du reçu.',
  'Say which account in the chart the money sits in, so the payment is posted against it as well as recorded in the cash book.':
      'Dites dans quel compte du plan se trouve l\'argent, pour que le paiement y soit passé en plus d\'être noté dans le livre de caisse.',
  'Say which account the cost belongs in, so it shows in the right part of the accounts.':
      'Dites à quel compte appartient la charge, pour qu\'elle apparaisse au bon endroit des comptes.',
  'The cost goes into the accounts and what the business owes goes up by the same. No cash or bank account is touched, because nothing has been paid yet.':
      'La charge entre dans les comptes et ce que doit l\'entreprise augmente d\'autant. Aucune caisse ni aucun compte bancaire n\'est touché, car rien n\'a encore été payé.',
  'The cost goes into the accounts, the tax inside it goes to its own account to be reclaimed, and the money the business holds falls by what was spent. The cash book and the ledger are written together.':
      'La charge entre dans les comptes, la taxe comprise va dans son propre compte pour être récupérée, et l\'argent de l\'entreprise baisse de ce qui a été dépensé. Le livre de caisse et le grand livre sont écrits ensemble.',
  'The tax cannot be bigger than what was spent.':
      'La taxe ne peut pas dépasser ce qui a été dépensé.',
  'Recording…': 'Enregistrement…',
  'A customer is added here, or by naming one while raising an invoice.':
      'Un client s\'ajoute ici, ou en le nommant en émettant une facture.',
  'Add a customer': 'Ajouter un client',
  'Address (optional)': 'Adresse (facultatif)',
  'Cannot remove {name}': 'Impossible de retirer {name}',
  'Change details': 'Modifier les informations',
  'Email (optional)': 'E-mail (facultatif)',
  'Keep them': 'Le garder',
  'More for {name}': 'Plus pour {name}',
  'Nobody is on the books yet.': 'Personne n\'est encore dans les livres.',
  'Remove {name}?': 'Retirer {name} ?',
  'Tap a customer for their account. A name can be corrected here; a customer with invoices stays, because their invoices point at them.':
      'Touchez un client pour voir son compte. Un nom peut être corrigé ici ; un client qui a des factures reste, car ses factures renvoient à lui.',
  'They have never been billed, so nothing is lost. Any invoice raised against them later would name a new customer.':
      'Aucune facture ne lui a jamais été adressée, donc rien n\'est perdu. Une facture émise plus tard à son nom désignerait un nouveau client.',
  '{name} is off the books.': '{name} est retiré des livres.',
  '{name} is on the books.': '{name} est dans les livres.',
  '{name} is updated.': '{name} est mis à jour.',
  'Your customers': 'Vos clients',
  'A customer needs a name.': 'Un client doit avoir un nom.',
  'Bought on': 'Acheté le',
  'By kind': 'Par type',
  'Code': 'Code',
  'Delivery van': 'Camionnette de livraison',
  'Head office': 'Siège',
  'Kind': 'Type',
  'Nothing is on the register yet': 'Rien n\'est encore au registre',
  'Rate a year (optional)': 'Taux par an (facultatif)',
  'Record a purchase': 'Enregistrer un achat',
  'Record a vehicle, a machine or a computer and the register will write it off a month at a time, so what the business is worth stays honest.':
      'Enregistrez un véhicule, une machine ou un ordinateur et le registre l\'amortira mois par mois, pour que la valeur de l\'entreprise reste juste.',
  'The register writes it off over the years you will use it, a month at a time.':
      'Le registre l\'amortit sur les années où vous l\'utiliserez, mois par mois.',
  'These have no useful life recorded, so nothing is being written off them: {names}. Open each one and give it a life.':
      'Ceux-ci n\'ont pas de durée d\'utilisation enregistrée, rien n\'est donc amorti : {names}. Ouvrez chacun et donnez-lui une durée.',
  'VEH-001': 'VEH-001',
  'What it cost': 'Ce qu\'il a coûté',
  'What it is': 'Ce que c\'est',
  'What you hold': 'Ce que vous détenez',
  'Where it is kept (optional)': 'Où il est gardé (facultatif)',
  'Worth at the end': 'Valeur à la fin',
  'Worth now': 'Valeur actuelle',
  'Written off': 'Amorti',
  'Years it will be used': 'Années d\'utilisation',
  '1 thing held, bought for {cost}, with {off} written off so far.':
      '1 bien détenu, acheté {cost}, dont {off} amortis jusqu\'ici.',
  '{count} things held, bought for {cost}, with {off} written off so far.':
      '{count} biens détenus, achetés {cost}, dont {off} amortis jusqu\'ici.',
  'A share of what is left each year, so the charges are bigger now and smaller later. Leave the rate empty to use its life.':
      'Une part de ce qui reste chaque année, donc des charges plus fortes au début et plus faibles ensuite. Laissez le taux vide pour utiliser sa durée.',
  'Charged for the time you have actually held it, so the month it arrived is charged only for the days from then.':
      'Calculé sur le temps où vous l\'avez vraiment détenu : le mois de son arrivée n\'est compté qu\'à partir de ce jour.',
  'Record it': 'L\'enregistrer',
  'The same every month: what it cost, less what it will be worth at the end, spread over the months you will use it.':
      'La même chose chaque mois : ce qu\'il a coûté, moins ce qu\'il vaudra à la fin, réparti sur les mois où vous l\'utiliserez.',
  'Type the cost as a figure, like 4500.00.':
      'Saisissez le coût en chiffres, par exemple 4500.00.',
  'Type the rate as a percentage a year, like 25, or leave it empty to use the life.':
      'Saisissez le taux en pourcentage par an, par exemple 25, ou laissez vide pour utiliser la durée.',
  'Type the years it will be used as a number.':
      'Saisissez le nombre d\'années d\'utilisation.',
  'Type what it will be worth at the end as a figure.':
      'Saisissez en chiffres ce qu\'il vaudra à la fin.',
  'of {cost}': 'sur {cost}',
  'the register of things you own': 'le registre de vos biens',
  '{count} more on the register have been sold or scrapped, and are listed below.':
      '{count} autres au registre ont été vendus ou mis au rebut, et sont listés ci-dessous.',
  'bought {day}': 'acheté le {day}',
  'Buildings': 'Bâtiments',
  'Machinery': 'Machines',
  'Equipment': 'Équipement',
  'Vehicles': 'Véhicules',
  'Furniture': 'Mobilier',
  'Computers': 'Ordinateurs',
  'Land': 'Terrains',
  'Other': 'Autre',
  'The same every month': 'La même chose chaque mois',
  'A share of what is left': 'Une part de ce qui reste',
  'For the time it was held': 'Selon le temps détenu',
  'Anything to note (optional)': 'Une remarque (facultatif)',
  'Charge it': 'L\'imputer',
  'Charge {month}?': 'Imputer {month} ?',
  'Given away': 'Donné',
  'How it went': 'Comment il est parti',
  'Nothing has been charged yet.': 'Rien n\'a encore été imputé.',
  'On': 'Le',
  'Record that it is gone': 'Enregistrer qu\'il est parti',
  'Scrapped': 'Mis au rebut',
  'Sold': 'Vendu',
  'The months charged': 'Les mois imputés',
  'This asset is not on the register.': 'Ce bien n\'est pas au registre.',
  'This month': 'Ce mois-ci',
  'What it cost, and what is left': 'Ce qu\'il a coûté, et ce qui reste',
  'What it fetched': 'Ce qu\'il a rapporté',
  'Writing an asset off is not the same as paying for it. The depreciation entry belongs in Accounting, where the month is closed.':
      'Amortir un bien n\'est pas le payer. L\'écriture d\'amortissement relève de la comptabilité, où le mois est clôturé.',
  '{month} charged and recorded.': '{month} imputé et enregistré.',
  'Charge {amount} for {month}': 'Imputer {amount} pour {month}',
  'It is down to what it was expected to be worth at the end, so there is nothing left to write off.':
      'Il est descendu à ce qu\'il devait valoir à la fin, il n\'y a donc plus rien à amortir.',
  'It is worth {amount} in the books today.':
      'Il vaut {amount} dans les livres aujourd\'hui.',
  'No useful life was recorded, so the register writes nothing off this. It will sit at what it cost for ever.':
      'Aucune durée d\'utilisation n\'a été enregistrée, le registre n\'amortit donc rien. Il restera à son coût pour toujours.',
  'One thing you own': 'Un bien que vous détenez',
  'That is {amount} less than it is worth, so the books will show a loss.':
      'C\'est {amount} de moins que sa valeur, les livres montreront donc une perte.',
  'That is {amount} more than it is worth, so the books will show a gain.':
      'C\'est {amount} de plus que sa valeur, les livres montreront donc un gain.',
  'This one has been sold or scrapped, so nothing more is written off it.':
      'Celui-ci a été vendu ou mis au rebut, rien de plus n\'est donc amorti.',
  'Type what it fetched as a figure, or 0.':
      'Saisissez en chiffres ce qu\'il a rapporté, ou 0.',
  'Type what it fetched as a figure, to see the gain or the loss.':
      'Saisissez en chiffres ce qu\'il a rapporté pour voir le gain ou la perte.',
  'left {amount}': 'reste {amount}',
  'this asset': 'ce bien',
  '{amount} comes off what it is worth, leaving {left}.':
      '{amount} est retiré de sa valeur, il reste {left}.',
  '{month} has already been charged. The next month to charge is {next}.':
      '{month} a déjà été imputé. Le prochain mois à imputer est {next}.',
  '{month} is charged': '{month} est imputé',
  '{month} would take {amount} off what it is worth.':
      '{month} retirerait {amount} de sa valeur.',
  'Bought for': 'Acheté pour',
  'Written off so far': 'Amorti jusqu\'ici',
  'Expected at the end': 'Prévu à la fin',
  'This one was registered without a date it arrived, so the time it has been held cannot be counted.':
      'Celui-ci a été enregistré sans date d\'arrivée, le temps de détention ne peut donc pas être compté.',
  'No useful life was recorded, so a charge by time has no rate to work from.':
      'Aucune durée d\'utilisation n\'a été enregistrée, une imputation selon le temps n\'a donc aucun taux de base.',
  'Give the supplier\'s own reference for this purchase, so the same one cannot be entered twice by accident.':
      'Donnez la référence du fournisseur pour cet achat, pour qu\'il ne puisse pas être saisi deux fois par erreur.',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the supplier showed.':
      'Ce que vaut un {currency} dans la monnaie de ce livre. Le moteur convertit à ce taux et garde ce que montrait le fournisseur.',
  'Say what one {currency} is worth in this Book\'s money, so the cost comes back out at a figure the books can use.':
      'Dites ce que vaut un {currency} dans la monnaie de ce livre, pour que le coût ressorte à un chiffre utilisable par les livres.',
  'Say what one {currency} is worth in this Book\'s money, so the stock is carried at a figure the books can use.':
      'Dites ce que vaut un {currency} dans la monnaie de ce livre, pour que le stock soit porté à un chiffre utilisable par les livres.',
  'Say what the purchase came to, which is the figure on the supplier\'s document.':
      'Dites le montant de l\'achat, c\'est-à-dire le chiffre du document du fournisseur.',
  'The supplier\'s own number on the document.':
      'Le numéro du fournisseur sur le document.',
  'The supplier\'s own number on the purchase.':
      'Le numéro du fournisseur sur l\'achat.',
  'The suppliers could not be read, so type the supplier\'s id instead: {readerror}':
      'Les fournisseurs n\'ont pas pu être lus, saisissez donc l\'identifiant du fournisseur : {readerror}',
  'A discount bigger than the purchase would leave nothing to pay for the stock.':
      'Une remise plus grande que l\'achat ne laisserait rien à payer pour le stock.',
  'Accounts payable goes down by what the supplier credits back, and purchases returns is credited by the same, so the cost taken in comes back out. No bank or cash account is touched.':
      'Les dettes fournisseurs baissent de ce que le fournisseur rembourse, et les retours sur achats sont crédités d\'autant, donc le coût entré ressort. Aucune caisse ni aucun compte bancaire n\'est touché.',
  'Comes out of the credit rather than being added to it, so the reclaim is reversed for what was claimed.':
      'Est compris dans l\'avoir plutôt qu\'ajouté, pour que la récupération soit annulée pour ce qui avait été réclamé.',
  'Damaged, wrong item, short delivery, and so on.':
      'Endommagé, mauvais article, livraison incomplète, etc.',
  'Discount (if any)': 'Remise (le cas échéant)',
  'Give this return a reference of your own, so the same one cannot be entered twice by accident.':
      'Donnez à ce retour votre propre référence, pour qu\'il ne puisse pas être saisi deux fois par erreur.',
  'Payable by': 'À payer avant le',
  'Rate on the day of the purchase': 'Taux le jour de l\'achat',
  'Rate on the day of the return': 'Taux le jour du retour',
  'Say what the supplier is crediting back, which is the figure on their credit note.':
      'Dites ce que le fournisseur rembourse, c\'est-à-dire le chiffre de son avoir.',
  'Say which supplier the goods went back to, so what they owe back is against a name rather than nobody.':
      'Dites à quel fournisseur la marchandise est retournée, pour que ce qu\'il doit soit au nom de quelqu\'un.',
  'Say which supplier the stock came from, so the money owed is against a name rather than nobody.':
      'Dites de quel fournisseur vient le stock, pour que l\'argent dû soit au nom de quelqu\'un.',
  'Sent back on': 'Renvoyé le',
  'So the same return cannot be recorded twice.':
      'Pour que le même retour ne puisse pas être enregistré deux fois.',
  'Stock, or inventory, goes up. Accounts payable goes up by the same. No bank or cash account is touched.':
      'Le stock augmente. Les dettes fournisseurs augmentent d\'autant. Aucune caisse ni aucun compte bancaire n\'est touché.',
  'Supplier already on the books': 'Fournisseur déjà dans les livres',
  'Supplier': 'Fournisseur',
  'Tax (if any)': 'Taxe (le cas échéant)',
  'The figure on the document, in the money it was raised in.':
      'Le chiffre du document, dans la monnaie où il a été émis.',
  'The gross figure on their credit note, in the money it was raised in.':
      'Le chiffre brut de son avoir, dans la monnaie où il a été émis.',
  'The purchase it reverses (if known)': 'L\'achat qu\'il annule (si connu)',
  'The stock arrives and the supplier is owed. Nothing leaves the bank, so this is not a payment.':
      'Le stock arrive et le fournisseur est créancier. Rien ne sort de la banque, ce n\'est donc pas un paiement.',
  'The stock goes back and the supplier owes you what it credits. No money arrives with this, so nothing is recorded against the bank.':
      'Le stock repart et le fournisseur vous doit ce qu\'il rembourse. Aucun argent n\'arrive avec cela, rien n\'est donc enregistré en banque.',
  'The tax cannot be bigger than the credit it came out of.':
      'La taxe ne peut pas dépasser l\'avoir dont elle fait partie.',
  'Their reference': 'Leur référence',
  'What it came to': 'Le montant',
  'What they are crediting back': 'Ce qu\'ils remboursent',
  'Which money it was raised in': 'Dans quelle monnaie il a été émis',
  'Which money the credit is in': 'Dans quelle monnaie est l\'avoir',
  'Who the goods went back to, and who owes you.':
      'À qui la marchandise est retournée, et qui vous doit.',
  'Who the stock came from, and who is now owed.':
      'D\'où vient le stock, et à qui l\'on doit maintenant.',
  'Why it went back (if any)': 'Pourquoi il est retourné (le cas échéant)',
  'Your reference for this return': 'Votre référence pour ce retour',
  '{name} · {owed} owed': '{name} · {owed} dû',
  'No date agreed': 'Aucune date convenue',
  'Record the purchase': 'Enregistrer l\'achat',
  'Record the return': 'Enregistrer le retour',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the customer was shown.':
      'Ce que vaut un {currency} dans la monnaie de ce livre. Le moteur convertit à ce taux et garde ce que le client a vu.',
  'Say what one {currency} is worth in this Book\'s money, so the sale comes back out at a figure the books can use.':
      'Dites ce que vaut un {currency} dans la monnaie de ce livre, pour que la vente ressorte à un chiffre utilisable par les livres.',
  'The customers could not be read, so type the customer\'s id instead: {readerror}':
      'Les clients n\'ont pas pu être lus, saisissez donc l\'identifiant du client : {readerror}',
  'A document carries no tax until one is chosen, and a tax posted under a rate keeps that rate when the rate changes.':
      'Un document ne porte aucune taxe tant qu\'aucune n\'est choisie, et une taxe passée à un taux garde ce taux quand le taux change.',
  'A tax to charge': 'Une taxe à appliquer',
  'Account it posts to': 'Compte où elle est passée',
  'Add a tax': 'Ajouter une taxe',
  'Both': 'Les deux',
  'Came back on': 'Revenu le',
  'Charged after': 'Appliquée après',
  'Charged on': 'Appliquée sur',
  'Comes out of the credit rather than being added to it, so the same tax is reversed as was charged.':
      'Est compris dans l\'avoir plutôt qu\'ajouté, pour que la même taxe soit annulée que celle facturée.',
  'Customer already on the books': 'Client déjà dans les livres',
  'Damaged, wrong item, not what was ordered, and so on.':
      'Endommagé, mauvais article, pas ce qui avait été commandé, etc.',
  'Fill in the usual taxes': 'Remplir les taxes habituelles',
  'Give the tax a name, like VAT.': 'Donnez un nom à la taxe, comme TVA.',
  'Give the tax a percentage.': 'Donnez un pourcentage à la taxe.',
  'It applies from {today}.': 'Elle s\'applique à partir du {today}.',
  'Leave this alone unless the percentage should be worked out on top of another tax.':
      'Ne touchez à rien ici sauf si le pourcentage doit se calculer en plus d\'une autre taxe.',
  'Not in force on this day.': 'Pas en vigueur ce jour-là.',
  'Percentage': 'Pourcentage',
  'Purchases': 'Achats',
  'Right': 'D\'accord',
  'Sales returns goes up by the credit, and accounts receivable comes down by the same, so what the customer owes falls. Any tax inside the credit leaves the expense it was charged to and the liability it was owed to. No bank or cash account is touched.':
      'Les retours sur ventes augmentent de l\'avoir, et les créances clients baissent d\'autant, donc ce que doit le client diminue. Toute taxe comprise dans l\'avoir quitte la charge et la dette où elle figurait. Aucune caisse ni aucun compte bancaire n\'est touché.',
  'Sales': 'Ventes',
  'Save this tax': 'Enregistrer cette taxe',
  'Say what is being credited back, which is the figure on the credit note.':
      'Dites ce qui est remboursé, c\'est-à-dire le chiffre de l\'avoir.',
  'Say which account it posts to, or it cannot be charged.':
      'Dites sur quel compte elle est passée, sinon elle ne peut pas être appliquée.',
  'Say which customer sent the goods back, so what they owe is reduced against a name rather than nobody.':
      'Dites quel client a renvoyé la marchandise, pour que ce qu\'il doit baisse au nom de quelqu\'un.',
  'That is more than {invoice} was billed at ({total}). A bigger credit would leave the customer owing less than nothing.':
      'C\'est plus que le montant facturé par {invoice} ({total}). Un avoir plus grand laisserait le client devoir moins que rien.',
  'The gross figure on the credit note, in the money it was raised in.':
      'Le chiffre brut de l\'avoir, dans la monnaie où il a été émis.',
  'The gross figure on the credit note. {invoice} was billed at {total}.':
      'Le chiffre brut de l\'avoir. {invoice} a été facturée {total}.',
  'The invoice it reverses (if known)': 'La facture qu\'il annule (si connue)',
  'The sale is taken back and the customer owes less. No money goes out with this, so nothing is recorded against the bank.':
      'La vente est reprise et le client doit moins. Aucun argent ne sort avec cela, rien n\'est donc enregistré en banque.',
  'The taxes this Book charges': 'Les taxes que ce livre applique',
  'This tax was not saved': 'Cette taxe n\'a pas été enregistrée',
  'VAT': 'TVA',
  'VAT, withholding on contracts, and named zero-rated and exempt entries, on the accounts this Book already has. Nothing is overwritten, and no rate changes by itself later.':
      'La TVA, la retenue sur contrats et des lignes nommées à taux zéro et exonérées, sur les comptes que ce livre a déjà. Rien n\'est écrasé, et aucun taux ne change tout seul plus tard.',
  'What is being credited back': 'Ce qui est remboursé',
  'Who sent the goods back, and who owes less.':
      'Qui a renvoyé la marchandise, et qui doit moins.',
  'Why it came back (if any)': 'Pourquoi il est revenu (le cas échéant)',
  '{invoicenumber} is settled. The sale itself posts in Journal entries.':
      '{invoicenumber} est réglée. La vente elle-même se comptabilise dans Écritures.',
  '{amount} recorded. {outstanding} still to come in.':
      '{amount} enregistré. {outstanding} reste à encaisser.',
  '{value} is in {description}. Its ledger entry is one tap on that receipt.':
      '{value} est dans {description}. Son écriture est à un toucher sur ce reçu.',
  'This Book\'s chart has no Accounts Receivable account, so the sale cannot be posted from here. Add one in Chart of accounts.':
      'Le plan de ce livre n\'a pas de compte Clients, la vente ne peut donc pas être comptabilisée ici. Ajoutez-en un dans Plan comptable.',
  'This Book\'s chart has no Sales account, so the sale cannot be posted from here. Add one in Chart of accounts.':
      'Le plan de ce livre n\'a pas de compte Ventes, la vente ne peut donc pas être comptabilisée ici. Ajoutez-en un dans Plan comptable.',
  'Post the sale': 'Comptabiliser la vente',
  'Dr {accountnumber} {accountname}  {value}':
      'Débit {accountnumber} {accountname}  {value}',
  'Cr {accountnumber} {accountname}  {value}':
      'Crédit {accountnumber} {accountname}  {value}',
  '{value} is what the customer pays. Any tax is taken out of it and each tax goes to its own account.':
      '{value} est ce que paie le client. Les taxes en sont retirées et chacune va sur son propre compte.',
  'The taxes this Book charges could not be read, so this sale will be posted without tax. {taxtrouble}':
      'Les taxes que facture ce livre n\'ont pas pu être lues, cette vente sera donc comptabilisée sans taxe. {taxtrouble}',
  'Reference {invoicenumber}. Posted entries are corrected by reversing them, never edited.':
      'Référence {invoicenumber}. Une écriture comptabilisée se corrige en la contrepassant, jamais en la modifiant.',
  '{invoicenumber} is in the ledger, carried at {totalamount} in this Book\'s money.':
      '{invoicenumber} est dans le grand livre, portée à {totalamount} dans la monnaie de ce livre.',
  '{invoicenumber} is in the ledger.':
      '{invoicenumber} est dans le grand livre.',
  'Record a payment': 'Enregistrer un paiement',
  'Settled': 'Réglée',
  '{value} still to come in': '{value} reste à encaisser',
  'Raised {invoicedate} · due {duedate}':
      'Émise le {invoicedate} · échéance {duedate}',
  'Money': 'Monnaie',
  'Less discount': 'Moins la remise',
  'Owed': 'Dû',
  'Paid': 'Payé',
  'Still owing': 'Reste dû',
  '{description} · {value} at {valuex}': '{description} · {value} à {valuex}',
  'Post the sale to the ledger': 'Comptabiliser la vente au grand livre',
  'This sale is in the ledger under reference {invoicenumber}.':
      'Cette vente est dans le grand livre sous la référence {invoicenumber}.',
  'Dr Accounts Receivable, Cr Sales, for {value}. You will see the entry before it is posted.':
      'Débit Clients, Crédit Ventes, pour {value}. Vous verrez l\'écriture avant qu\'elle soit comptabilisée.',
  'Take this sale back': 'Annuler cette vente',
  'Goods come back: the customer is credited {value} in full, and the tax the sale carried leaves its own expense and what you owe.':
      'Les marchandises reviennent : le client est crédité de {value} en entier, et la taxe de la vente sort de sa charge et de ce que vous devez.',
  'Recording a payment here is bookkeeping against the invoice. The money reaching the ledger is a journal entry, and this screen writes one through the same route as Accounting does.':
      'Enregistrer un paiement ici le note contre la facture. L\'argent qui arrive au grand livre est une écriture, et cet écran en écrit une par le même chemin que la Comptabilité.',
  '{value} is not in the cash book yet':
      '{value} n\'est pas encore dans le livre de caisse',
  'The invoice knows it was paid. Record where the money went so the cash book knows it too.':
      'La facture sait qu\'elle a été payée. Indiquez où est allé l\'argent pour que le livre de caisse le sache aussi.',
  'That is not a figure.': 'Ce n\'est pas un montant.',
  'A payment has to be more than nothing.':
      'Un paiement doit être supérieur à zéro.',
  'That is more than the {value} still owing.':
      'C’est plus que les {value} encore dus.',
  'Amount received': 'Montant reçu',
  '{value} is still owing on this invoice':
      '{value} reste dû sur cette facture',
  'Account Type': 'Type de compte',
  'Account name': 'Nom du compte',
  'Add a bank account': 'Ajouter un compte bancaire',
  'Add account': 'Ajouter le compte',
  'Add it to this Book': 'L\'ajouter à ce livre',
  'Add the first account': 'Ajouter le premier compte',
  'Bank Accounts': 'Comptes bancaires',
  'Bank account added to this Book.': 'Compte bancaire ajouté à ce livre.',
  'Bank account disconnected.': 'Compte bancaire retiré.',
  'Main current account': 'Compte courant principal',
  'Disconnect': 'Retirer',
  'Disconnect bank account?': 'Retirer le compte bancaire ?',
  'Last four digits (optional)': 'Quatre derniers chiffres (facultatif)',
  'Name the account as you would on a statement, for example "Main current account". Its statement can then be kept alongside the entries you post. No number longer than its last four digits is ever stored.':
      'Nommez le compte comme sur un relevé, par exemple « Compte courant principal ». Son relevé peut alors être gardé à côté des écritures que vous passez. Aucun numéro plus long que ses quatre derniers chiffres n’est jamais conservé.',
  'No bank accounts yet': 'Aucun compte bancaire pour le moment',
  'The account was not taken off: {reason}':
      'Le compte n\'a pas été retiré : {reason}',
  'The bank account was not added: {reason}':
      'Le compte bancaire n\'a pas été ajouté : {reason}',
  'This keeps a named bank account beside a Book, so its statement can be matched with the entries you post. Add one by name; nothing here logs in to your bank, and only the last four digits of a number are ever kept.':
      'Ceci garde un compte bancaire nommé à côté d\'un livre, pour rapprocher son relevé des écritures que vous passez. Ajoutez-en un par son nom ; rien ici ne se connecte à votre banque, et seuls les quatre derniers chiffres d\'un numéro sont conservés.',
  '{label} will be taken off this Book. Its entries are not touched.':
      '{label} sera retiré de ce livre. Ses écritures ne sont pas touchées.',
  'Name the account': 'Nommez le compte',
  'Code, such as 1100': 'Code, par exemple 1100',
  'Group your accounts the way you want to read them, such as Current assets under Assets.':
      'Regroupez vos comptes comme vous voulez les lire, par exemple Actifs courants sous Actifs.',
  'In no group': 'Dans aucun groupe',
  'Make a group': 'Créer un groupe',
  'Make the group': 'Créer le groupe',
  'Name, such as Current assets': 'Nom, par exemple Actifs courants',
  'Put {account} in': 'Mettre {account} dans',
  'Remove {name}': 'Retirer {name}',
  'Under no other group': 'Sous aucun autre groupe',
  'Under {code} {name}': 'Sous {code} {name}',
  'Total {net}': 'Total {net}',
  'Total {net}. Accounts: {accounts}': 'Total {net}. Comptes : {accounts}',
  'This discount was not saved': 'Cette remise n\'a pas été enregistrée',
  'Add a discount': 'Ajouter une remise',
  'A discount is a percentage or a sum of money. It can be given on every invoice it fits, or offered and taken only when somebody asks for it, and it can be for every customer or only the ones you name.':
      'Une remise est un pourcentage ou une somme d\'argent. Elle peut être accordée sur chaque facture qui y correspond, ou proposée et appliquée seulement sur demande, et elle peut valoir pour tous les clients ou seulement ceux que vous nommez.',
  'A discount comes off before tax, so the customer is taxed on what they pay. An invoice keeps the discount it was raised with, even if the rule changes later.':
      'Une remise s\'applique avant taxe, donc le client est taxé sur ce qu\'il paie. Une facture garde la remise avec laquelle elle a été émise, même si la règle change ensuite.',
  'Give the discount a name.': 'Donnez un nom à la remise.',
  'This Book already has a discount called {name}. Give this one a different name.':
      'Ce livre a déjà une remise appelée {name}. Donnez un autre nom à celle-ci.',
  'Say the percentage it takes off, like 10.':
      'Indiquez le pourcentage qu\'elle retire, par exemple 10.',
  'Say the sum of money it takes off, like 250.00.':
      'Indiquez la somme qu\'elle retire, par exemple 250.00.',
  'Say the day it starts applying, like 2026-01-01.':
      'Indiquez le jour où elle commence à s\'appliquer, par exemple 2026-01-01.',
  'Say the day it stops applying, like 2026-12-31. Every discount runs from a day to a day.':
      'Indiquez le jour où elle cesse de s\'appliquer, par exemple 2026-12-31. Chaque remise court d\'un jour à un autre.',
  'Name the customers this discount is for, or make it for every customer.':
      'Nommez les clients concernés par cette remise, ou appliquez-la à tous les clients.',
  'A new discount': 'Une nouvelle remise',
  'Trade terms': 'Conditions commerciales',
  'A percentage': 'Un pourcentage',
  'A sum of money': 'Une somme d\'argent',
  'Given automatically': 'Accordée automatiquement',
  'Comes off every invoice it fits, without anyone asking.':
      'S\'applique à chaque facture qui y correspond, sans que personne ne la demande.',
  'Offered on an invoice, and taken only when somebody asks for it.':
      'Proposée sur une facture, et appliquée seulement quand quelqu\'un la demande.',
  'For every customer': 'Pour tous les clients',
  'Any customer who is invoiced takes it.': 'Tout client facturé en bénéficie.',
  'Only the customers named below take it.':
      'Seuls les clients nommés ci-dessous en bénéficient.',
  'Customers': 'Clients',
  'ACME-1, OTHER-2': 'ACME-1, AUTRE-2',
  'Only once an invoice reaches': 'Seulement quand une facture atteint',
  'leave empty for every invoice': 'laisser vide pour toutes les factures',
  'Starts applying': 'Commence à s\'appliquer',
  'Stops applying': 'Cesse de s\'appliquer',
  'Every discount runs from a day to a day.':
      'Chaque remise court d\'un jour à un autre.',
  'The engine decides the figure, and says why not when it refuses.':
      'Le moteur décide du montant, et dit pourquoi quand il refuse.',
  'A new account, {name}, was opened for this and marked provisional. You can rename it or move its balance later.':
      'Un nouveau compte, {name}, a été ouvert pour ceci et marqué provisoire. Vous pourrez le renommer ou déplacer son solde plus tard.',
  'This opens a new account, {name}, marked provisional. You can rename it or move its balance later.':
      'Ceci ouvre un nouveau compte, {name}, marqué provisoire. Vous pourrez le renommer ou déplacer son solde plus tard.',
};
