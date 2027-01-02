// The app's words in Spanish, by their English words. A word missing here is shown in English.

const Map<String, String> wordsEs = {
  'Personal finance': 'Finanzas personales',
  'Budgets': 'Presupuestos',
  'Bank accounts': 'Cuentas bancarias',
  'Household finance': 'Finanzas del hogar',
  'Group savings': 'Ahorro en grupo',
  'Non-profit organizations': 'Organizaciones sin fines de lucro',
  'Balance sheet': 'Balance general',
  'Income statement': 'Estado de resultados',
  'Proof nothing has changed': 'Prueba de que nada ha cambiado',
  'How the year has gone': 'Cómo ha ido el año',
  'What I measure': 'Lo que mido',
  'How am I doing': 'Cómo voy',
  'Books in order': 'Libros en orden',
  'What you owe the taxman': 'Lo que debes a Hacienda',
  'The tax ledger': 'El libro de impuestos',
  'The currencies you keep': 'Las monedas que manejas',
  'The taxes you charge': 'Los impuestos que cobras',
  'The discounts you give': 'Los descuentos que das',
  'Close the month': 'Cerrar el mes',
  'Where you stand': 'Dónde estás',
  'Everyone you bill': 'Todos a quienes facturas',
  'Sales invoices': 'Facturas de venta',
  'What you owe': 'Lo que debes',
  'When you must pay': 'Cuándo debes pagar',
  'What you planned': 'Lo que planeaste',
  'Things you own': 'Lo que posees',
  'Payroll': 'Nómina',
  'Cash book': 'Libro de caja',
  'Chart of accounts': 'Plan de cuentas',
  'Groups of accounts': 'Grupos de cuentas',
  'Journal entries': 'Asientos de diario',
  'Ledger': 'Mayor',
  'General ledger': 'Libro mayor',
  'Bank statement': 'Extracto bancario',
  'Who owes you': 'Quién te debe',
  'Trial balance': 'Balanza de comprobación',
  'Cash flow statement': 'Estado de flujos de efectivo',
  'Restate the month': 'Reexpresar el mes',
  'Your first day': 'Tu primer día',
  'Stock bought on account': 'Existencias compradas a crédito',
  'What the rules did': 'Lo que hicieron las reglas',
  'Record what happened': 'Registrar lo que pasó',
  'An expense': 'Un gasto',
  'A cost not yet billed': 'Un costo aún no facturado',
  'Paid up front': 'Pagado por adelantado',
  'Wear on what you own': 'El desgaste de lo que posees',
  'What you expect not to be paid': 'Lo que esperas que no te paguen',
  'Closing the year': 'Cerrar el año',
  'When your year starts': 'Cuándo empieza tu año',
  'What comes back by itself': 'Lo que se repite solo',
  'Where your business is': 'Dónde está tu negocio',
  'Countries you are in': 'Los países donde estás',
  'A day in other calendars': 'Un día en otros calendarios',
  'Working days and holidays': 'Días laborables y festivos',
  'Stock that is not what the books say':
      'Existencias que no cuadran con los libros',
  'Money that could not be placed': 'Dinero que no se pudo asignar',
  'Goods back from a customer': 'Mercancía devuelta por un cliente',
  'Goods back to a supplier': 'Mercancía devuelta a un proveedor',
  'What you hold in each money': 'Lo que tienes en cada moneda',
  'What the rate did': 'Lo que hizo el tipo de cambio',
  'Financial ratios': 'Ratios financieros',
  'Recurring bills and income, debts, investments and tax estimation':
      'Facturas e ingresos recurrentes, deudas, inversiones y estimación de impuestos',
  'Budget planning with variance analysis':
      'Planificación del presupuesto con análisis de desviaciones',
  'Connected accounts and balances': 'Cuentas conectadas y saldos',
  'Analyze household income, expenses, assets and liabilities':
      'Analizar ingresos, gastos, bienes y deudas del hogar',
  'Household budget planning with variance analysis':
      'Presupuesto del hogar con análisis de desviaciones',
  'Savings groups: members, contribution cycles and payouts':
      'Grupos de ahorro: miembros, ciclos de aportes y pagos',
  'Shared budget planning with variance analysis':
      'Presupuesto compartido con análisis de desviaciones',
  'NPO profiles, size bands, donations and donor-grade reports':
      'Perfiles de organizaciones, tamaños, donaciones e informes para donantes',
  'Statement of financial position': 'Estado de situación financiera',
  'Statement of activities': 'Estado de actividades',
  'Programme budget planning with variance analysis':
      'Presupuesto de programas con análisis de desviaciones',
  'That every posted entry is still what it was when it was written':
      'Que cada asiento sigue siendo como se escribió',
  'Each month so far: what came in, what went out, what stayed':
      'Cada mes hasta ahora: lo que entró, salió y quedó',
  'The figures this Book reads, and adding your own':
      'Las cifras que lee este libro, y las tuyas',
  'What you have made so far, against the same days before, with what you hold and what is owed':
      'Lo que has ganado hasta ahora, frente a los mismos días antes, con lo que tienes y lo que se debe',
  'Whether the ledger adds up, what is still in draft, and whether suppliers agree':
      'Si el mayor cuadra, qué sigue en borrador y si los proveedores están de acuerdo',
  'Tax charged on sales, tax reclaimed on purchases, and what is due':
      'Impuesto cobrado en ventas, recuperado en compras, y lo que se debe',
  'Each tax as its own account: what it charged, what was taken back, and what has been paid over':
      'Cada impuesto en su cuenta: lo que cobró, lo que se recuperó y lo que se pagó',
  'The money this Book deals in, and the decimal places each currency has':
      'Las monedas de este libro, y los decimales de cada una',
  'Each tax, its rate and account, and the day it starts applying':
      'Cada impuesto, su tasa, su cuenta y el día en que empieza a aplicarse',
  'Each discount, what it takes off, who it is for, and whether it is given automatically':
      'Cada descuento, lo que resta, para quién es y si se da solo',
  'Make a month final, so nothing more is posted into it':
      'Cerrar un mes, para que no se registre nada más en él',
  'Money held, owed to you, owed by you, and what you have made':
      'Dinero en mano, lo que te deben, lo que debes, y lo que has ganado',
  'Your customers, how to reach them, and what each one owes':
      'Tus clientes, cómo contactarlos y lo que debe cada uno',
  'Bill a customer, and see what is still to come in':
      'Facturar a un cliente y ver lo que falta por cobrar',
  'Suppliers owed money, bills received, and what you have paid':
      'Proveedores a pagar, facturas recibidas y lo que has pagado',
  'What is late, what falls due this week, and what can wait':
      'Lo que está atrasado, lo que vence esta semana y lo que puede esperar',
  'What each account may take up, and what it actually took up':
      'Lo que cada cuenta puede gastar y lo que realmente gastó',
  'Vehicles, machines and equipment, and what is left of what they cost':
      'Vehículos, máquinas y equipos, y lo que queda de lo que costaron',
  'A month of pay: what each person takes home, and what it costs':
      'Un mes de sueldos: lo que cobra cada persona y lo que cuesta',
  'What the business holds, and every receipt and payment':
      'Lo que tiene el negocio, y cada cobro y pago',
  'Your business account structure': 'La estructura de cuentas de tu negocio',
  'Your own groups, such as Current assets, and their totals':
      'Tus propios grupos, como Activo corriente, y sus totales',
  'Record and review double-entry transactions':
      'Registrar y revisar asientos de partida doble',
  'Account-by-account transaction history':
      'El historial de movimientos, cuenta por cuenta',
  'Every account over a period: opening, movements, closing':
      'Cada cuenta en un periodo: apertura, movimientos, cierre',
  'Match a statement against what your books hold':
      'Conciliar un extracto con lo que tienen tus libros',
  'Who is late, by how much, and what to send them':
      'Quién va con retraso, cuánto y qué enviarles',
  'Who is waiting to be paid, by how much, and how late':
      'Quién espera cobrar, cuánto y con cuánto retraso',
  'Period-end debit and credit totals':
      'Totales de debe y haber al cierre del periodo',
  'Financial position statement': 'Estado de situación financiera',
  'Profit and loss statement': 'Estado de pérdidas y ganancias',
  'Where the money went, and what for': 'A dónde fue el dinero, y para qué',
  'Foreign balances at the closing rate, and the difference':
      'Saldos en moneda extranjera al tipo de cierre, y la diferencia',
  'What the business already had and owed, stated once':
      'Lo que el negocio ya tenía y debía, dicho una vez',
  'A credit purchase, into inventory and payables':
      'Una compra a crédito, a existencias y cuentas por pagar',
  'The runs your rules made, and what they posted':
      'Las ejecuciones de tus reglas y lo que registraron',
  'Money in or out, in your own words':
      'Dinero que entra o sale, en tus propias palabras',
  'Rent, fuel, wages: paid now or still owed':
      'Alquiler, combustible, sueldos: pagados ahora o aún debidos',
  'A month that used something, before the bill comes':
      'Un mes que usó algo, antes de que llegue la factura',
  'Money paid now for months the business has not used':
      'Dinero pagado ahora por meses que el negocio aún no ha usado',
  'A month of use on your assets, into the books':
      'Un mes de uso de tus bienes, en los libros',
  'An estimate standing against what customers owe':
      'Una estimación frente a lo que deben los clientes',
  'The year\'s profit moved to the owners\' equity':
      'El resultado del año pasado al patrimonio de los dueños',
  '1 January, or any other day': 'El 1 de enero, o cualquier otro día',
  'The rent, and anything else you pay again and again':
      'El alquiler y todo lo que pagas una y otra vez',
  'Your time zone: when your day starts and month ends':
      'Tu zona horaria: cuándo empieza tu día y termina tu mes',
  'Where you are registered, work and keep your records':
      'Dónde estás registrado, trabajas y guardas tus registros',
  'Ethiopian, Islamic, Hebrew, Persian and more':
      'Etíope, islámico, hebreo, persa y más',
  'The days you work and the holidays you keep':
      'Los días que trabajas y los festivos que guardas',
  'What a count found: a shortage, or stock found':
      'Lo que encontró un recuento: un faltante o existencias de más',
  'An amount out of suspense, into the account it belongs in':
      'Un importe sacado de pendientes a la cuenta a la que pertenece',
  'A return, taking the sale back and what they owe down':
      'Una devolución, que anula la venta y reduce lo que debe',
  'A return, taking the cost back out of what you owe':
      'Una devolución, que resta el costo de lo que debes',
  'Still owed to you, and still owed by you, money by money':
      'Lo que aún te deben y lo que aún debes, moneda por moneda',
  'Gains and losses from trading in another money':
      'Ganancias y pérdidas de operar en otra moneda',
  'Liquidity, solvency and profitability ratios':
      'Ratios de liquidez, solvencia y rentabilidad',
  'The standard you report under': 'La norma con la que informas',
  'Such as the IFRS for SMEs Accounting Standard, and the edition your reports name':
      'Como la norma NIIF para las PYMES, y la edición que citan tus informes',
  'What happened, before it is posted': 'Lo que pasó, antes de contabilizarlo',
  'Orders, deliveries, acceptances and money received, as they happened':
      'Pedidos, entregas, aceptaciones y dinero recibido, tal como ocurrieron',
  'Sales paid over time': 'Ventas pagadas a plazos',
  'A sale paid in instalments, what falls due when, and how its terms changed':
      'Una venta pagada a plazos, qué vence y cuándo, y cómo cambiaron sus condiciones',
  'Language': 'Idioma',
  'The language the app is shown in. Amounts are written the way it writes them, with every digit.':
      'El idioma de la aplicación. Los importes se escriben como él los escribe, con todas las cifras.',
  'Vimbai': 'Vimbai',
  'Find in this Book': 'Buscar en este libro',
  'Your organisations': 'Tus organizaciones',
  'Two-step sign-in': 'Inicio de sesión en dos pasos',
  'Change password': 'Cambiar la contraseña',
  'Sign out': 'Cerrar sesión',
  'Sync Offline Data': 'Sincronizar datos sin conexión',
  'Start a Book': 'Abrir un libro',
  'Sort books': 'Ordenar los libros',
  'Try again': 'Intentar de nuevo',
  'invited': 'invitado',
  'Book settings': 'Ajustes del libro',
  'Manage books, folders and members': 'Gestionar libros, carpetas y miembros',
  'Open Books': 'Abrir los libros',
  'YOUR BOOKS': 'TUS LIBROS',
  'Search books by name, folder or category':
      'Buscar libros por nombre, carpeta o categoría',
  'No books match your search': 'Ningún libro coincide con tu búsqueda',
  'No Books yet - create your first': 'Aún no hay libros: abre el primero',
  'Start or select a Book to see its services.':
      'Abre o elige un libro para ver sus servicios.',
  'Services for this Book': 'Servicios de este libro',
  'Personal context': 'Contexto personal',
  'tap to choose a Book context': 'toca para elegir un libro',
  'General tools:': 'Herramientas generales:',
  'Personal Book': 'Libro personal',
  'Household Book': 'Libro del hogar',
  'Group Book': 'Libro de grupo',
  'Business Book': 'Libro de empresa',
  'Non-profit Book': 'Libro de organización sin fines de lucro',
  'A new sale': 'Una nueva venta',
  'Every revision': 'Cada revisión',
  'From, such as 2027-04-01': 'Desde, por ejemplo 2027-04-01',
  'How many instalments': 'Cuántas cuotas',
  'How many instalments for the rest': 'Cuántas cuotas para el resto',
  'How many months apart': 'Con cuántos meses de separación',
  'Its currency, such as USD': 'Su moneda, por ejemplo USD',
  'No sale paid over time yet.': 'Aún no hay ventas pagadas a plazos.',
  'Record the change': 'Registrar el cambio',
  'Record the terms': 'Registrar las condiciones',
  'The first of them is due on, such as 2027-05-31':
      'La primera vence el, por ejemplo 2027-05-31',
  'The first one is due on, such as 2027-01-31':
      'La primera vence el, por ejemplo 2027-01-31',
  'The new price, if it changes': 'El nuevo precio, si cambia',
  'The price, such as 6000.00': 'El precio, por ejemplo 6000.00',
  'What is sold': 'Lo que se vende',
  'Who buys': 'Quién compra',
  'Whose law governs it, by two letters, if the sale says':
      'La ley que la rige, con dos letras, si la venta lo dice',
  'Your number for it, such as S-1': 'Tu número para ella, por ejemplo S-1',
  '{customer}, {price} in {count} instalments':
      '{customer}, {price} en {count} cuotas',
  '{what}, sold to {customer} for {price}':
      '{what}, vendido a {customer} por {price}',
  'Revision {number}, from {day}': 'Revisión {number}, desde el {day}',
  'caught up in the next instalment': 'recuperado en la próxima cuota',
  'the difference spread over the rest': 'la diferencia repartida en el resto',
  'the rest under a new plan': 'el resto con un nuevo plan',
  'governed by the law of {place}': 'regida por la ley de {place}',
  'Due on {day}': 'Vencida el {day}',
  'Falls due on {day}': 'Vence el {day}',
  'Due so far: {due}. Still to fall due: {rest}.':
      'Vencido hasta ahora: {due}. Aún por vencer: {rest}.',
  'Change the terms from a day': 'Cambiar las condiciones desde un día',
  'If some instalments are already due, how should the rest change?':
      'Si algunas cuotas ya vencieron, ¿cómo debe cambiar el resto?',
  'Catch up in the next instalment': 'Recuperar en la próxima cuota',
  'Spread the difference over the rest': 'Repartir la diferencia en el resto',
  'Pay the rest under a new plan': 'Pagar el resto con un nuevo plan',
  'Revision {number}, from {day}, recorded {recorded}: {price} in {count} instalments':
      'Revisión {number}, desde el {day}, registrada el {recorded}: {price} en {count} cuotas',
  'A note': 'Una nota',
  'As known on, such as 2027-01-15 (today if empty)':
      'Tal como se sabía el, por ejemplo 2027-01-15 (hoy si está vacío)',
  'How much money, if known': 'Cuánto dinero, si se sabe',
  'How much of it, such as 7': 'Cuánto, por ejemplo 7',
  'In which currency, such as USD': 'En qué moneda, por ejemplo USD',
  'In which unit, such as each or kg': 'En qué unidad, por ejemplo unidad o kg',
  'Nothing written down yet.': 'Aún no hay nada anotado.',
  'The day it happened, such as 2027-01-08':
      'El día en que pasó, por ejemplo 2027-01-08',
  'The reference of an event it corrects, if any':
      'La referencia de un evento que corrige, si lo hay',
  'The sale paid over time it is under, if any':
      'La venta a plazos a la que pertenece, si la hay',
  'What moved, such as widget': 'Lo que se movió, por ejemplo widget',
  'Who with': 'Con quién',
  'Write down what happened': 'Anotar lo que pasó',
  'Write it down': 'Anotarlo',
  'Your reference for it, such as D-1': 'Tu referencia, por ejemplo D-1',
  'This event was already written down; nothing was added.':
      'Este evento ya estaba anotado; no se añadió nada.',
  'Another event has this reference. Both are kept.':
      'Otro evento tiene esta referencia. Se guardan los dos.',
  'Written down. It is not posted.': 'Anotado. No se ha contabilizado.',
  'amount not given': 'importe no indicado',
  '{reference}, written down {day}': '{reference}, anotado el {day}',
  'under sale {sale}': 'en la venta {sale}',
  'corrects {reference}': 'corrige {reference}',
  'Order {order}: {ordered} {unit} {resource} ordered, {delivered} delivered, {accepted} accepted, {left} still to deliver.':
      'Pedido {order}: {ordered} {unit} {resource} pedidos, {delivered} entregados, {accepted} aceptados, {left} aún por entregar.',
  'Replaced by a correction': 'Reemplazado por una corrección',
  'Its name, such as Our cash basis':
      'Su nombre, por ejemplo Nuestra base de caja',
  'Its version, such as 1': 'Su versión, por ejemplo 1',
  'Or your own basis': 'O tu propia base',
  'Report under': 'Informar según',
  'Report under your own basis': 'Informar según tu propia base',
  'The edition of each year, as it applies':
      'La edición de cada año, según se aplique',
  'The {edition} edition applies to years starting on or after {day}.':
      'La edición {edition} se aplica a los años que empiezan el {day} o después.',
  'Apply the {edition} edition early':
      'Aplicar la edición {edition} por adelantado',
  'Accept': 'Aceptar',
  'Add': 'Añadir',
  'Admin': 'Administrador',
  'Book inbox - capture & organize records':
      'Bandeja del libro: capturar y ordenar registros',
  'Bookkeeper': 'Tenedor de libros',
  'Cancel': 'Cancelar',
  'Folder name': 'Nombre de la carpeta',
  'Folder name (empty = no folder)':
      'Nombre de la carpeta (vacío = sin carpeta)',
  'Invite': 'Invitar',
  'Invite member': 'Invitar a un miembro',
  'Move': 'Mover',
  'New': 'Nuevo',
  'New folder': 'Nueva carpeta',
  'Remove from folder': 'Quitar de la carpeta',
  'Treasurer': 'Tesorero',
  'Username or email': 'Usuario o correo electrónico',
  'Viewer': 'Lector',
  'Your Books': 'Tus libros',
  'Offline - showing local books only':
      'Sin conexión: solo los libros de este dispositivo',
  'Move "{book}"': 'Mover «{book}»',
  'Book unfiled': 'Libro fuera de carpeta',
  'Moved to "{folder}"': 'Movido a «{folder}»',
  'That Book was not moved: {reason}': 'Ese libro no se movió: {reason}',
  'Move to folder': 'Mover a una carpeta',
  'Change folder': 'Cambiar de carpeta',
  'That Book was not taken out of its folder: {reason}':
      'Ese libro no se sacó de su carpeta: {reason}',
  'The name they signed up with': 'El nombre con el que se registró',
  'Invitation sent to {name}': 'Invitación enviada a {name}',
  'Nobody was invited: {reason}': 'No se invitó a nadie: {reason}',
  'That invitation was not accepted: {reason}':
      'Esa invitación no se aceptó: {reason}',
  'Synced: pushed {pushed}, pulled {pulled}':
      'Sincronizado: {pushed} enviados, {pulled} recibidos',
  'The sync did not run: {reason}': 'La sincronización no se hizo: {reason}',
  'Sync now': 'Sincronizar ahora',
  'New book': 'Nuevo libro',
  'ORGANIZATION BOOKS': 'LIBROS DE ORGANIZACIÓN',
  '"{name}" is now your active Book': '«{name}» es ahora tu libro activo',
  'Accept this invitation to manage the Book.':
      'Acepta esta invitación para gestionar el libro.',
  'Active': 'Activo',
  'Book name': 'Nombre del libro',
  'Change to admin (can invite others)':
      'Cambiar a administrador (puede invitar)',
  'Change to bookkeeper (can post)':
      'Cambiar a tenedor de libros (puede contabilizar)',
  'Change to viewer (can read)': 'Cambiar a lector (puede leer)',
  'Could not change {who}: {reason}': 'No se pudo cambiar a {who}: {reason}',
  'Could not invite them: {reason}':
      'No se pudo invitar a esa persona: {reason}',
  'Could not leave the Book: {reason}': 'No se pudo salir del libro: {reason}',
  'Could not save: {reason}': 'No se pudo guardar: {reason}',
  'Delete': 'Eliminar',
  'Delete "{name}"?': '¿Eliminar «{name}»?',
  'Delete this Book': 'Eliminar este libro',
  'Deleted "{name}"': '«{name}» eliminado',
  'Description': 'Descripción',
  'Invite to "{name}"': 'Invitar a «{name}»',
  'Invited': 'Invitado',
  'Keep it': 'Conservarlo',
  'Leave': 'Salir',
  'Leave "{name}"?': '¿Salir de «{name}»?',
  'Leave this Book': 'Salir de este libro',
  'MEMBERS': 'MIEMBROS',
  'Make active Book': 'Hacerlo el libro activo',
  'Members unavailable offline': 'Miembros no disponibles sin conexión',
  'Not synced just now: {reason}': 'No se sincronizó ahora: {reason}',
  'Only an empty Book can go. Once it has postings, it stays.':
      'Solo se puede eliminar un libro vacío. Cuando tiene asientos, se queda.',
  'Push and pull this Book\'s entries':
      'Enviar y recibir los asientos de este libro',
  'Rename': 'Cambiar el nombre',
  'Rename Book': 'Cambiar el nombre del libro',
  'Save': 'Guardar',
  'Sharing': 'Compartir',
  'Stay': 'Quedarse',
  'Stop being in it. Entries already on this phone are kept.':
      'Dejar de estar en él. Los asientos ya en este teléfono se conservan.',
  'Sync "{name}" now': 'Sincronizar «{name}» ahora',
  'Synced "{name}": pushed {pushed}, pulled {pulled}':
      '«{name}» sincronizado: {pushed} enviados, {pulled} recibidos',
  'Take out of this Book': 'Quitar de este libro',
  'This cannot be undone. A Book with postings, or with other people in it, will not be deleted.':
      'No se puede deshacer. Un libro con asientos, o con otras personas, no se eliminará.',
  'Use this Book everywhere in the app':
      'Usar este libro en toda la aplicación',
  'What happened in this Book': 'Lo que pasó en este libro',
  'What is this Book for?': '¿Para qué es este libro?',
  'Who changed what, and when': 'Quién cambió qué, y cuándo',
  'You left "{name}"': 'Saliste de «{name}»',
  'You will stop seeing this Book, and nothing you post will reach it. What is already on this phone can stay.':
      'Dejarás de ver este libro y nada de lo que contabilices llegará a él. Lo que ya está en este teléfono puede quedarse.',
  '{tier} - you are {role}{folder}': '{tier}: eres {role}{folder}',
  'Amount': 'Importe',
  'Amount must be a number, such as 250':
      'El importe debe ser un número, por ejemplo 250',
  'Annual income': 'Ingresos anuales',
  'Annual rate %': 'Tasa anual %',
  'Annual rate must be a number, such as 12.5':
      'La tasa anual debe ser un número, por ejemplo 12.5',
  'Balance due: {value}': 'Saldo a pagar: {value}',
  'Balance {balance} - pay {monthly}/mo - {left}':
      'Saldo {balance}: pagar {monthly} al mes, {left}',
  'this payment never pays it off': 'este pago nunca la salda',
  '{months} months left': 'quedan {months} meses',
  'Bill': 'Factura',
  'Debts': 'Deudas',
  'Deductions': 'Deducciones',
  'Effective rate: {value}': 'Tasa efectiva: {value}',
  'Estimate': 'Estimar',
  'Estimate your annual tax': 'Estimar tu impuesto anual',
  'Estimated tax: {value}': 'Impuesto estimado: {value}',
  'Frequency': 'Frecuencia',
  'Income': 'Ingresos',
  'Income, deductions and PAYE paid must be numbers':
      'Los ingresos, las deducciones y el impuesto ya retenido deben ser números',
  'Investments': 'Inversiones',
  'Monthly withholding: {value}': 'Retención mensual: {value}',
  'Name': 'Nombre',
  'New debt': 'Nueva deuda',
  'New investment': 'Nueva inversión',
  'New recurring transaction': 'Nueva transacción recurrente',
  'Next due (YYYY-MM-DD)': 'Próximo vencimiento (AAAA-MM-DD)',
  'No debts tracked yet.': 'Aún no hay deudas registradas.',
  'No investments yet.': 'Aún no hay inversiones.',
  'No recurring transactions yet.': 'Aún no hay transacciones recurrentes.',
  'PAYE already paid': 'Impuesto ya retenido',
  'Pay': 'Pagar',
  'Payment - {name}': 'Pago: {name}',
  'Portfolio: {value} (gain {gain})': 'Cartera: {value} (ganancia {gain})',
  'Price must be a number, such as 12.50':
      'El precio debe ser un número, por ejemplo 12.50',
  'Price per unit': 'Precio por unidad',
  'Principal': 'Capital',
  'Principal must be a number, such as 5000':
      'El capital debe ser un número, por ejemplo 5000',
  'Record': 'Registrar',
  'Recurring': 'Recurrente',
  'Tax': 'Impuesto',
  'Taxable income: {value}': 'Ingreso gravable: {value}',
  'Term (months)': 'Plazo (meses)',
  'Units': 'Unidades',
  'Units must be a number, such as 10':
      'Las unidades deben ser un número, por ejemplo 10',
  '{units} units @ {cost} - now {price}':
      '{units} unidades a {cost}, ahora {price}',
  '{currency} {amount} - {frequency} - next {nextdue}':
      '{currency} {amount}, {frequency}, próxima el {nextdue}',
  'Your recurring transactions': 'tus transacciones recurrentes',
  'Your debts': 'tus deudas',
  'Your investments': 'tus inversiones',
  'weekly': 'semanal',
  'monthly': 'mensual',
  'quarterly': 'trimestral',
  'yearly': 'anual',
  '{what} could not be read just now.': 'No se pudo leer {what} ahora.',
  'Add member': 'Añadir miembro',
  'Add members first': 'Añade miembros primero',
  'Advance': 'Avanzar',
  'Advance cycle': 'Avanzar el ciclo',
  'Advance cycle?': '¿Avanzar el ciclo?',
  'Contribute': 'Aportar',
  'Contribution amount': 'Importe de la aportación',
  'Contribution amount (optional)': 'Importe de la aportación (opcional)',
  'Contribution recorded': 'Aportación registrada',
  'Contributions': 'Aportaciones',
  'Create': 'Crear',
  'Cycle {currentcycle}': 'Ciclo {currentcycle}',
  'Cycle {currentcycle} - pool {totalpool} - {membercount} members - {contributionfrequency}':
      'Ciclo {currentcycle}, fondo {totalpool}, {membercount} miembros, {contributionfrequency}',
  'Description (optional)': 'Descripción (opcional)',
  'Enter a group name and a positive contribution amount':
      'Indica un nombre de grupo y un importe de aportación positivo',
  'Enter a member name': 'Indica el nombre del miembro',
  'Enter a positive amount': 'Indica un importe positivo',
  'Every 2 weeks': 'Cada 2 semanas',
  'biweekly': 'quincenal',
  'Group created': 'Grupo creado',
  'Group name': 'Nombre del grupo',
  'Member': 'Miembro',
  'Member added': 'Miembro añadido',
  'Member name': 'Nombre del miembro',
  'Members': 'Miembros',
  'Monthly': 'Mensual',
  'Weekly': 'Semanal',
  'Move "{name}" from cycle {currentcycle} to cycle {nextcycle}? New contributions will count toward the new cycle.':
      '¿Pasar «{name}» del ciclo {currentcycle} al ciclo {nextcycle}? Las nuevas aportaciones contarán para el nuevo ciclo.',
  'New group': 'Nuevo grupo',
  'New savings group': 'Nuevo grupo de ahorro',
  'No savings groups yet. Create your first group to start tracking contributions, cycles and payouts.':
      'Aún no hay grupos de ahorro. Crea tu primer grupo para seguir aportaciones, ciclos y pagos.',
  'Notes (optional)': 'Notas (opcional)',
  'Now in cycle {currentcycle}': 'Ahora en el ciclo {currentcycle}',
  'Payouts': 'Pagos',
  'Phone (optional)': 'Teléfono (opcional)',
  'Pool: {totalpool} - {membercount} members':
      'Fondo: {totalpool}, {membercount} miembros',
  'Record contribution': 'Registrar aportación',
  'That contribution was not recorded: {reason}':
      'Esa aportación no se registró: {reason}',
  'That member was not added: {reason}': 'Ese miembro no se añadió: {reason}',
  'That payout was not made: {reason}': 'Ese pago no se hizo: {reason}',
  'The contribution is not an amount. Nobody was added.':
      'La aportación no es un importe. No se añadió a nadie.',
  'The group was not created: {reason}': 'El grupo no se creó: {reason}',
  'contribution: {contributionamount}{phone}':
      'aportación: {contributionamount}{phone}',
  'cycle {cyclenumber}{notes}': 'ciclo {cyclenumber}{notes}',
  '{payoutamount} - cycle {cyclenumber}': '{payoutamount}, ciclo {cyclenumber}',
  'Your savings groups': 'tus grupos de ahorro',
  'This savings group': 'este grupo de ahorro',
  'Amount (USD)': 'Importe (USD)',
  'Annual revenue (USD, optional)': 'Ingresos anuales (USD, opcional)',
  'Annual revenue must be a number, such as 50000':
      'Los ingresos anuales deben ser un número, por ejemplo 50000',
  'Assets: {assets}': 'Activos: {assets}',
  'Business': 'Empresa',
  'Close': 'Cerrar',
  'Could not load organizations - are you offline?':
      'No se pudieron cargar las organizaciones. ¿Estás sin conexión?',
  'Creditors (owed)': 'Acreedores (adeudado)',
  'Customer': 'Cliente',
  'Donor name': 'Nombre del donante',
  'Financial position': 'Situación financiera',
  'Liabilities: {liabilities}': 'Pasivos: {liabilities}',
  'Net assets: {netassets}': 'Activos netos: {netassets}',
  'New organization': 'Nueva organización',
  'No organizations yet. Create one for your spaza shop, company, trust, church or NGO - Vimbai scales from a sole trader to a national federation.':
      'Aún no hay organizaciones. Crea una para tu tienda, empresa, fundación, iglesia u ONG. Vimbai sirve desde un comerciante individual hasta una federación nacional.',
  'No shareholders yet.': 'Aún no hay accionistas.',
  'Non-profit': 'Sin ánimo de lucro',
  'Nothing owed to vendors.': 'No se debe nada a proveedores.',
  'Organization name': 'Nombre de la organización',
  'Partnership': 'Sociedad colectiva',
  'Private company': 'Sociedad privada',
  'Public company (PLC)': 'Sociedad anónima cotizada',
  'Purchase recorded - it is now owed to the vendor':
      'Compra registrada. Ahora se le debe al proveedor.',
  'Receipt {receiptno} issued': 'Recibo {receiptno} emitido',
  'Record donation': 'Registrar donación',
  'Record purchase': 'Registrar compra',
  'Record purchase (on credit)': 'Registrar compra (a crédito)',
  'Record revenue': 'Registrar ingreso',
  'Record sale': 'Registrar venta',
  'Shareholders': 'Accionistas',
  'That donation was not recorded: {reason}':
      'Esa donación no se registró: {reason}',
  'That purchase was not recorded: {reason}':
      'Esa compra no se registró: {reason}',
  'That sale was not recorded: {reason}': 'Esa venta no se registró: {reason}',
  'That was not created: {reason}': 'No se creó: {reason}',
  'The creditors could not be read just now: {reason}':
      'No se pudieron leer los acreedores ahora: {reason}',
  'The reports could not be read just now: {reason}':
      'No se pudieron leer los informes ahora: {reason}',
  'The shareholders could not be read just now: {reason}':
      'No se pudieron leer los accionistas ahora: {reason}',
  'Total net: {totalnet}': 'Total neto: {totalnet}',
  'Total owed: {totalowed} USD': 'Total adeudado: {totalowed} USD',
  'Vendor name': 'Nombre del proveedor',
  'View reports': 'Ver informes',
  'What was bought': 'Qué se compró',
  '{fund}: net {net}': '{fund}: neto {net}',
  '{name} - creditors': '{name}, acreedores',
  '{name} - reports': '{name}, informes',
  '{name} - shareholders': '{name}, accionistas',
  '{name}: {shares} shares ({amountpaid} paid in). Investor verify code: {verifycode}':
      '{name}: {shares} acciones ({amountpaid} desembolsados). Código de verificación del inversor: {verifycode}',
  '{size} ({kind}), revenue {revenue} USD':
      '{size} ({kind}), ingresos {revenue} USD',
  '{vendor}: owed {owed} USD': '{vendor}: adeudado {owed} USD',
  'not issued': 'no emitido',
  'non-profit': 'sin ánimo de lucro',
  'business': 'empresa',
  'partnership': 'sociedad colectiva',
  'private company': 'sociedad privada',
  'public company (PLC)': 'sociedad anónima cotizada',
  'Sole trader': 'Comerciante individual',
  'Small (community trust / business)': 'Pequeña (fundación local o empresa)',
  'Medium (single office)': 'Mediana (una sola oficina)',
  'Large (multi-branch)': 'Grande (varias sucursales)',
  'Extra-large (federation / group)': 'Muy grande (federación o grupo)',
  'As 2026-01. Its own month is the first share.':
      'Con el formato 2026-01. Ese mes se lleva la primera parte.',
  'Cash entries': 'Asientos de caja',
  'Cash entry {cashentryid}': 'Asiento de caja {cashentryid}',
  'Confirm restoration': 'Confirmar la restauración',
  'Confirm the schedule against the original payment documents. Vimbai will add the register row using the existing journal and cash entry.':
      'Confirma el calendario con los documentos de pago originales. Vimbai añadirá la fila del registro a partir del asiento de diario y del asiento de caja existentes.',
  'Draft total · {total}': 'Total provisional · {total}',
  'Every month of it has been used up.': 'Ya se usaron todos sus meses.',
  'How many months it covers': 'Cuántos meses cubre',
  'Journal {journalentryid}': 'Diario {journalentryid}',
  'Journal {journalid}': 'Diario {journalid}',
  'Money already paid for something used over several months is not one month\'s cost. It is kept as something the business still has, and each month takes its share out of it.':
      'El dinero ya pagado por algo que se usa durante varios meses no es el gasto de un solo mes. Se guarda como algo que la empresa todavía tiene, y cada mes toma su parte.',
  'Monthly release history': 'Historial de las partes mensuales',
  'Nothing has been paid up front yet. Anything recorded here appears until its months are used up.':
      'Todavía no se ha pagado nada por adelantado. Lo que se registre aquí aparece hasta que se usen sus meses.',
  'Optional: insurance, rent in advance, a licence.':
      'Opcional: un seguro, un alquiler por adelantado, una licencia.',
  'Original expense account': 'Cuenta de gasto original',
  'Original months of cover': 'Meses de cobertura originales',
  'Original start month': 'Mes de inicio original',
  'Paid from': 'Pagado desde',
  'Paid from {name}': 'Pagado desde {name}',
  'Possible cash entry {cashcandidateid}':
      'Posible asiento de caja {cashcandidateid}',
  'Preview register': 'Vista previa del registro',
  'Preview register · {reference}': 'Vista previa del registro · {reference}',
  'Restore register': 'Restaurar el registro',
  'Restore this register?': '¿Restaurar este registro?',
  'Review the original journal and cash entry before releasing another month.':
      'Revisa el asiento de diario y el asiento de caja originales antes de liberar otro mes.',
  'Some months need journal review before they can be confirmed.':
      'Algunos meses necesitan revisión en el diario antes de confirmarse.',
  'Still to be used': 'Pendiente de usar',
  'The account the money sits in': 'La cuenta donde queda el dinero',
  'The cost each month takes its share into.':
      'El gasto al que cada mes lleva su parte.',
  'The ledger credits this one; the cash book moves the other.':
      'El mayor abona esta; el libro de caja mueve la otra.',
  'The month the cover starts': 'El mes en que empieza la cobertura',
  'The policy number, or whatever you would call it.':
      'El número de póliza, o como lo llamarías.',
  'Unregistered prepayments': 'Pagos anticipados no registrados',
  'Use the original payment documents to confirm the schedule.':
      'Usa los documentos de pago originales para confirmar el calendario.',
  'Use up {nextmonth} · {nextamount}': 'Usar {nextmonth} · {nextamount}',
  'What it becomes as it is used': 'En qué se convierte a medida que se usa',
  'What it was for': 'Para qué era',
  'What was paid': 'Lo que se pagó',
  'Your reference': 'Tu referencia',
  '{stilltouse} still to be used of {total} paid, over {months} months from {coversfrom}.':
      '{stilltouse} pendiente de usar de {total} pagados, durante {months} meses desde {coversfrom}.',
  'Choose the cost': 'Elegir el gasto',
  'Recording...': 'Registrando…',
  'Record what was paid': 'Registrar lo que se pagó',
  'No cash-only prepayment candidates found.':
      'No se encontró ningún pago anticipado solo en caja.',
  'No unregistered prepayment journals found.':
      'No se encontró ningún asiento de pago anticipado sin registrar.',
  'Scanning cash book': 'Leyendo el libro de caja',
  'Scanning journal': 'Leyendo el diario',
  'Scan next page': 'Leer la página siguiente',
  'Scan cash book': 'Leer el libro de caja',
  'Scan journal': 'Leer el diario',
  'Checking evidence': 'Comprobando las pruebas',
  'Check evidence': 'Comprobar las pruebas',
  'Verified': 'Verificado',
  'Verified from journal history':
      'Verificado a partir del historial del diario',
  'Needs journal review': 'Necesita revisión en el diario',
  'All': 'Todo',
  'Capture': 'Capturar',
  'Continuous scan': 'Escaneo continuo',
  'Discard': 'Descartar',
  'Discard record?': '¿Descartar este registro?',
  'Done': 'Listo',
  'Errors': 'Errores',
  'Extracted fields': 'Campos extraídos',
  'Extracted text': 'Texto extraído',
  'Incomplete': 'Incompleto',
  'Keep': 'Conservar',
  'Keep photographing pages until done':
      'Sigue fotografiando páginas hasta terminar',
  'Multiple pages or a bulky record': 'Varias páginas o un registro voluminoso',
  'New note': 'Nueva nota',
  'Not discarded: {reason}': 'No descartado: {reason}',
  'Not organized into the Book: {reason}': 'No ordenado en el libro: {reason}',
  'Organize into Book': 'Ordenar en el libro',
  'Organized': 'Ordenado',
  'Posted to the Book from that record':
      'Asentado en el libro a partir de este registro',
  'Quick note for Vimbai to organize': 'Nota rápida para que Vimbai la ordene',
  'Receipt, invoice, statement page...': 'Recibo, factura, página de extracto…',
  'Record a video': 'Grabar un vídeo',
  'Saved to this Book\'s inbox. Nothing has read it yet.':
      'Guardado en la bandeja de este libro. Todavía nada lo ha leído.',
  'Scan next': 'Escanear la siguiente',
  'Status: {value}': 'Estado: {value}',
  'Suggested record': 'Registro sugerido',
  'Take a photo': 'Tomar una foto',
  'That page was not captured: {reason}': 'Esa página no se capturó: {reason}',
  'That was not captured: {reason}': 'No se capturó: {reason}',
  'This captured record will be removed from the Book inbox.':
      'Este registro se quitará de la bandeja del libro.',
  'Transcribed text': 'Texto transcrito',
  'Type a note': 'Escribir una nota',
  'e.g. Paid school fees 200 USD': 'p. ej. Pagué la matrícula escolar 200 USD',
  '{count} page(s) saved to this Book\'s inbox.':
      '{count} página(s) guardada(s) en la bandeja de este libro.',
  '{pendingsync} record(s) saved offline - will sync when online':
      '{pendingsync} registro(s) guardado(s) sin conexión, se sincronizarán al volver la conexión',
  '{scanned} page(s) captured so far. Scan another page?':
      '{scanned} página(s) capturada(s) hasta ahora. ¿Escanear otra página?',
  'Photo capture': 'Foto',
  'Video capture': 'Vídeo',
  'Voice note': 'Nota de voz',
  'Document': 'Documento',
  'Typed note': 'Nota escrita',
  'Received': 'Recibido',
  'Processing': 'Procesando',
  'AI extracted': 'Extraído por la IA',
  'Needs review': 'Necesita revisión',
  'Corrected': 'Corregido',
  'Failed': 'Falló',
  '{name} inbox': 'Bandeja de {name}',
  'Book inbox': 'Bandeja del libro',
  'This Book\'s inbox': 'La bandeja de este libro',
  'No records waiting. Capture anything with the camera and it waits here until you accept it into the Book.':
      'No hay registros en espera. Captura lo que sea con la cámara y esperará aquí hasta que lo aceptes en el libro.',
  'Nothing here yet.': 'Aún no hay nada aquí.',
  'Add one': 'Añadir una',
  'Always the last day of the month': 'Siempre el último día del mes',
  'Due {day}': 'Por asentar desde el {day}',
  'Into {into}, from {from}': 'A {into}, desde {from}',
  'It does not come back any more, and what still waits is not posted. What is in the books stays there.':
      'Ya no vuelve, y lo que aún espera no se asienta. Lo que ya está en los libros se queda.',
  'It has no last day': 'No tiene último día',
  'Leave the next one out': 'Saltar la próxima',
  'Leave this one out': 'Saltar esta',
  'Nothing yet.': 'Nada todavía.',
  'Post what is due': 'Asentar lo que vence',
  'Rent': 'Alquiler',
  'Stop': 'Detener',
  'Stop it': 'Detenerla',
  'Stop {description}?': '¿Detener {description}?',
  'Stopped': 'Detenida',
  'This day is past. Everything from then until today will be due at once.':
      'Este día ya pasó. Todo lo que va de ese día a hoy vencerá de una vez.',
  'What comes back': 'Lo que se repite',
  'What it is for': 'Para qué es',
  'Write down once what comes back, such as the rent. Vimbai posts it on its day.':
      'Anota una vez lo que se repite, como el alquiler. Vimbai lo asienta en su día.',
  '{posted} in the books': '{posted} en los libros',
  'It does not come again.': 'No vuelve a ocurrir.',
  'Next on {day}': 'Próxima el {day}',
  'Choose an account': 'Elegir una cuenta',
  'No last day': 'Sin último día',
  'How often': 'Con qué frecuencia',
  'On a day you do not work': 'En un día que no trabajas',
  'Post it on that day all the same': 'Asentarla ese día de todos modos',
  'Post it on the next working day': 'Asentarla el siguiente día hábil',
  'Post it on the working day before': 'Asentarla el día hábil anterior',
  'Every day': 'Cada día',
  'Every week': 'Cada semana',
  'Every two weeks': 'Cada dos semanas',
  'Every month': 'Cada mes',
  'Every three months': 'Cada tres meses',
  'Every six months': 'Cada seis meses',
  'Every year': 'Cada año',
  'Say what it is for.': 'Di para qué es.',
  'Write the amount, like 750.00.': 'Escribe el importe, por ejemplo 750.00.',
  'Choose both accounts.': 'Elige las dos cuentas.',
  'Choose two different accounts.': 'Elige dos cuentas distintas.',
  'The last day comes before the first.':
      'El último día es anterior al primero.',
  'Add a figure you watch, and it appears on How am I doing.':
      'Añade una cifra que sigas y aparecerá en Cómo voy.',
  'Add a measure': 'Añadir una medida',
  'Add it': 'Añadirla',
  'As it stands at the end, not what moved':
      'Como queda al final, no lo que se movió',
  'Leave it': 'Dejarla',
  'Marketing spend': 'Gasto en marketing',
  'Only the money accounts': 'Solo las cuentas de dinero',
  'Show it first': 'Mostrarla primero',
  'Stop measuring it': 'Dejar de medirla',
  'Stop measuring {label}': 'Dejar de medir {label}',
  'Stop measuring {label}?': '¿Dejar de medir {label}?',
  'The figure leaves the screens. Nothing it counted is changed: the accounts and entries behind it stay exactly as they are.':
      'La cifra deja las pantallas. Nada de lo que contaba cambia: las cuentas y los asientos que la forman quedan exactamente igual.',
  'These are the figures this Book reads. Each one is a row, so adding or dropping one changes no code.':
      'Estas son las cifras que lee este libro. Cada una es una fila, así que añadir o quitar una no cambia ningún código.',
  'This Book measures nothing yet.': 'Este libro todavía no mide nada.',
  'What it counts': 'Qué cuenta',
  'What it is called': 'Cómo se llama',
  'Which accounts': 'Qué cuentas',
  'Which documents': 'Qué documentos',
  'Which entries': 'Qué asientos',
  'not yet posted': 'aún no asentados',
  'What this Book measures': 'Lo que mide este libro',
  'What its accounts held at the end': 'Lo que tenían sus cuentas al final',
  'What its accounts moved over the period':
      'Lo que movieron sus cuentas en el periodo',
  'What money its accounts held at the end':
      'El dinero que tenían sus cuentas al final',
  'What money its accounts moved over the period':
      'El dinero que movieron sus cuentas en el periodo',
  'What its {named} accounts held at the end':
      'Lo que tenían sus cuentas {named} al final',
  'What its {named} accounts moved over the period':
      'Lo que movieron sus cuentas {named} en el periodo',
  'What money its {named} accounts held at the end':
      'El dinero que tenían sus cuentas {named} al final',
  'What money its {named} accounts moved over the period':
      'El dinero que movieron sus cuentas {named} en el periodo',
  'What is still owed on purchases': 'Lo que aún se debe de las compras',
  'What is still owed on sales': 'Lo que aún se debe de las ventas',
  'What tax is set aside': 'El impuesto apartado',
  'How many entries are posted': 'Cuántos asientos están asentados',
  'How many entries are not yet posted':
      'Cuántos asientos aún no están asentados',
  'One measure less others': 'Una medida menos otras',
  '{from}, on its own': '{from}, sola',
  '{from} less {minus}': '{from} menos {minus}',
  'One measure as a share of another': 'Una medida como parte de otra',
  '{of} as a share of {over}': '{of} como parte de {over}',
  'A figure this Book reads': 'Una cifra que lee este libro',
  'Worked out from {source}': 'Calculado a partir de {source}',
  '{said}. Shown first.': '{said}. Se muestra primero.',
  'What accounts of one kind moved, or held':
      'Lo que las cuentas de un tipo movieron o tenían',
  'What is still owed on sales or purchases':
      'Lo que aún se debe de ventas o compras',
  'How many entries are in a state': 'Cuántos asientos están en un estado',
  'One measure less another': 'Una medida menos otra',
  'The measure to take a share of': 'La medida de la que se toma una parte',
  'The measure to start from': 'La medida de partida',
  'The measure it is a share of': 'La medida de la que es parte',
  'The measure to take away': 'La medida que se resta',
  'Say what the measure is called.': 'Di cómo se llama la medida.',
  'This Book measures nothing yet, so there is nothing to work from. Add a plain measure first.':
      'Este libro todavía no mide nada, así que no hay de dónde partir. Añade primero una medida sencilla.',
  'Employing people cost {cost} once the employer\'s own {employer} is counted. The wages sit in account {wagesaccount}, what is held for others in {deductionsaccount}, and what the staff are owed in {netaccount}.':
      'Emplear personal costó {cost} contando la parte del empleador, {employer}. Los salarios están en la cuenta {wagesaccount}, lo retenido para otros en {deductionsaccount} y lo que se debe al personal en {netaccount}.',
  'What comes off everybody\'s pay, such as pension or social security, and what the business pays on top. Nothing is taken off unless you enter it here or under a person, so check the rates you use.':
      'Lo que se descuenta del salario de todos, como la pensión o la seguridad social, y lo que la empresa paga además. No se descuenta nada que no escribas aquí o en una persona, así que revisa las tasas que usas.',
  '1 person': '1 persona',
  '{count} people': '{count} personas',
  'Add at least one person and what they are paid, then work out the run.':
      'Añade al menos una persona y lo que cobra, y luego calcula la nómina.',
  'Also: {name}, {size}. {kind}.': 'También: {name}, {size}. {kind}.',
  'An extra payment': 'Un pago extra',
  'Another line for everybody': 'Otra línea para todos',
  'Another person': 'Otra persona',
  'Cancel this run': 'Cancelar esta nómina',
  'Dated the last day of {period}. No money moves: the wages that were paid belong in the cash book.':
      'Con fecha del último día de {period}. No se mueve dinero: los salarios pagados van en el libro de caja.',
  'For everybody': 'Para todos',
  'For people already paid for this month, such as a bonus':
      'Para personas ya pagadas este mes, como una bonificación',
  'Give {what} either a percentage or an amount, and not both.':
      'Da a {what} un porcentaje o un importe, no los dos.',
  'Gross pay, and what comes off this person alone. An amount here takes the place of a line of the same name for everybody, so enter 0 for somebody who does not pay it.':
      'Salario bruto, y lo que se descuenta solo a esta persona. Un importe aquí sustituye la línea del mismo nombre para todos, así que escribe 0 para quien no la pague.',
  'Gross {gross}, {withheld} off, takes home {net}':
      'Bruto {gross}, {withheld} descontados, neto {net}',
  'In the books': 'En los libros',
  'Month': 'Mes',
  'Not now': 'Ahora no',
  'One of the lines for everybody has no name.':
      'Una de las líneas para todos no tiene nombre.',
  'One of the people on this run has no name.':
      'Una de las personas de esta nómina no tiene nombre.',
  'Post it to the books': 'Asentarla en los libros',
  'Post it': 'Asentar',
  'Post the wages for {period}': 'Asentar los salarios de {period}',
  'Remove': 'Quitar',
  'Say what {who} is paid, or clear their row.':
      'Di cuánto cobra {who}, o vacía su fila.',
  'Say which month this payroll is for, as 2026-11.':
      'Di a qué mes corresponde esta nómina, con el formato 2026-11.',
  'Start another run': 'Empezar otra nómina',
  'Start from {monthbefore}': 'Partir de {monthbefore}',
  'The books now say': 'Los libros dicen ahora',
  'The pay runs of {month} could not be read: {reason}':
      'No se pudieron leer las nóminas de {month}: {reason}',
  'The payroll for {period} is in the books.':
      'La nómina de {period} está en los libros.',
  'The payroll period, as 2026-11':
      'El periodo de la nómina, con el formato 2026-11',
  'The work cost {cost}: {gross} of wages and {employer} the business adds on top. {net} is owed to the staff, and {held} is held for the tax authority, the pension fund and anybody else it is owed to.':
      'El trabajo costó {cost}: {gross} de salarios y {employer} que la empresa añade. {net} se debe al personal y {held} queda retenido para la autoridad tributaria, el fondo de pensiones y cualquier otro a quien se deba.',
  'There is no pay run for {month} to start from.':
      'No hay nómina de {month} de la que partir.',
  'These figures do not add up, so they will not be posted.':
      'Estas cifras no cuadran, así que no se asentarán.',
  'This approves the run and puts it into the books. No money moves. Reference {reference}; once it is in the books it cannot be edited.':
      'Esto aprueba la nómina y la asienta en los libros. No se mueve dinero. Referencia {reference}; una vez en los libros no se puede editar.',
  'This payroll costs {cost} {currency}':
      'Esta nómina cuesta {cost} {currency}',
  'What each person gets': 'Lo que recibe cada persona',
  'What it does': 'Qué hace',
  'What this posts': 'Lo que esto asienta',
  'Who is paid': 'A quién se paga',
  'Work it out again': 'Volver a calcular',
  'Work out the run': 'Calcular la nómina',
  'You have changed something since. Work the run out again before it goes into the books.':
      'Has cambiado algo desde entonces. Vuelve a calcular la nómina antes de que entre en los libros.',
  'approved, not in the books yet': 'aprobada, aún no en los libros',
  'being put into the books': 'asentándose en los libros',
  'cancelled': 'cancelada',
  'in the books': 'en los libros',
  'worked out, not approved': 'calculada, no aprobada',
  '{percent}% of gross pay': '{percent}% del salario bruto',
  '{period} · reference {reference}, dated {entrydate}. Gross wages {gross}, {withheld} withheld, {owed} owed to staff.':
      '{period} · referencia {reference}, con fecha {entrydate}. Salarios brutos {gross}, {withheld} retenidos, {owed} debidos al personal.',
  '{reference}: {state}. {people}, {period}.':
      '{reference}: {state}. {people}, {period}.',
  '{state} · {people} · costs {cost}': '{state} · {people} · cuesta {cost}',
  'Percent of gross pay': 'Porcentaje del salario bruto',
  'On no more pay than (if there is a limit)':
      'Sobre un salario no mayor de (si hay tope)',
  'Or a fixed amount': 'O un importe fijo',
  'Gross pay': 'Salario bruto',
  'Income tax (if any)': 'Impuesto sobre la renta (si hay)',
  'Medical aid (if any)': 'Seguro médico (si hay)',
  'Other deductions (if any)': 'Otras deducciones (si hay)',
  'Net pay out': 'Neto pagado',
  'Paid by the business on top': 'Pagado además por la empresa',
  'Cost to the business': 'Coste para la empresa',
  'Added to pay': 'Añadido al salario',
  'Taken off: income tax': 'Descontado: impuesto sobre la renta',
  'Taken off: social security': 'Descontado: seguridad social',
  'Taken off: pension': 'Descontado: pensión',
  'Taken off: medical aid': 'Descontado: seguro médico',
  'Taken off: something else': 'Descontado: otra cosa',
  'pay': 'el salario',
  'income tax': 'el impuesto sobre la renta',
  'medical aid': 'el seguro médico',
  'other deductions': 'las otras deducciones',
  'percentage': 'el porcentaje',
  'amount': 'el importe',
  'ceiling': 'el tope',
  '{who}\'s {what} cannot be less than nothing.':
      'Para {who}, {what} no puede ser menos que nada.',
  '{who}\'s {what} is not an amount: "{text}".':
      'Para {who}, {what} no es un importe: "{text}".',
  'What one unit of that money is worth in the Book\'s money. Needed whenever a money is named.':
      'Cuánto vale una unidad de esa moneda en la moneda del libro. Necesario siempre que se indique una moneda.',
  'A code such as USD. Leave empty when the customer pays in the money this Book keeps.':
      'Un código como USD. Déjalo vacío cuando el cliente paga en la moneda de este libro.',
  'A one-off discount': 'Un descuento puntual',
  'Add a line': 'Añadir una línea',
  'An invoice bills a customer for what you sold them. Raising one here does not post to the ledger: the entry that records the sale is still yours to make in Journal entries.':
      'Una factura cobra al cliente lo que le vendiste. Emitirla aquí no asienta nada en el mayor: el asiento que registra la venta sigue siendo tuyo, en Asientos de diario.',
  'Billed in another money': 'Facturado en otra moneda',
  'Customer name': 'Nombre del cliente',
  'Discount': 'Descuento',
  'Due on a day you do not work: {why}.':
      'Vence en un día que no trabajas: {why}.',
  'How the Book will name this invoice': 'Cómo llamará el libro a esta factura',
  'Invoice number': 'Número de factura',
  'Lines': 'Líneas',
  'No invoices raised yet': 'Aún no hay facturas emitidas',
  'Off the total, before tax. Leave empty for none.':
      'Sobre el total, antes de impuestos. Déjalo vacío si no hay.',
  'Quantity': 'Cantidad',
  'Raise an invoice': 'Emitir una factura',
  'Remove this line': 'Quitar esta línea',
  'The rate': 'El tipo',
  'This Book has no customers yet, so name the first one here.':
      'Este libro aún no tiene clientes, así que nombra aquí el primero.',
  'Total': 'Total',
  'Unit price': 'Precio unitario',
  'What was sold': 'Lo que se vendió',
  'Who owes what': 'Quién debe qué',
  'Nothing is owing on this Book\'s invoices.':
      'No se debe nada en las facturas de este libro.',
  'Choose a customer, or name a new one.':
      'Elige un cliente, o nombra uno nuevo.',
  'Give at least one line a description, a quantity and a price.':
      'Da al menos a una línea una descripción, una cantidad y un precio.',
  'Make it {day}': 'Pasarla al {day}',
  'Payment due {day}': 'Pago el {day}',
  'Raise it': 'Emitirla',
  'Raised {day}': 'Emitida el {day}',
  'Raising…': 'Emitiendo…',
  'The due date cannot be before the invoice date.':
      'El vencimiento no puede ser anterior a la fecha de la factura.',
  'The invoices': 'Las facturas',
  '{invoicenumber} raised for {total}': '{invoicenumber} emitida por {total}',
  '{owing} still to come in across {count} invoices.':
      '{owing} aún por cobrar en {count} facturas.',
  '{owing} still to come in on 1 invoice.':
      '{owing} aún por cobrar en 1 factura.',
  '{reading} The engine gives this without being asked.':
      '{reading} El motor lo concede sin que se pida.',
  'Add a day': 'Añadir un día',
  'Add a holiday': 'Añadir un festivo',
  'An expected day can still be a day or two earlier or later. Once it is announced, add it under the same name as one day only.':
      'Un día previsto todavía puede moverse uno o dos días. Cuando se anuncie, añádelo con el mismo nombre como un solo día.',
  'Days after it': 'Días después',
  'Days you open all the same': 'Días que abres de todos modos',
  'Holidays in {year}': 'Festivos en {year}',
  'Holidays you keep': 'Festivos que guardas',
  'It holds from today on. Days before keep theirs.':
      'Vale desde hoy. Los días anteriores conservan los suyos.',
  'Its name': 'Su nombre',
  'Keep these days': 'Guardar estos días',
  'None.': 'Ninguno.',
  'Say which days you work to see their dates.':
      'Di qué días trabajas para ver sus fechas.',
  'Such as a Saturday for counting stock.':
      'Por ejemplo, un sábado para contar existencias.',
  'Take {words} away': 'Quitar {words}',
  'The days you work': 'Los días que trabajas',
  'The next year': 'El año siguiente',
  'The year before': 'El año anterior',
  'You have not said yet which days you work.':
      'Todavía no has dicho qué días trabajas.',
  'A day you open although it is closed':
      'Un día que abres aunque sea de descanso',
  'The same date every year': 'La misma fecha cada año',
  'A weekday of a month': 'Un día de la semana de un mes',
  'So many days from Easter': 'Tantos días desde Pascua',
  'A day of another calendar, such as Eid':
      'Un día de otro calendario, como el Eid',
  'One day only': 'Un solo día',
  'Nothing more happens': 'No pasa nada más',
  'From a Sunday it moves to the next working day':
      'Si cae en domingo pasa al siguiente día hábil',
  'It moves to the next working day': 'Pasa al siguiente día hábil',
  'It moves to the nearest working day': 'Pasa al día hábil más cercano',
  'When it is': 'Cuándo es',
  'Which one': 'Cuál',
  'The first': 'El primero',
  'The second': 'El segundo',
  'The third': 'El tercero',
  'The fourth': 'El cuarto',
  'The last': 'El último',
  'Weekday': 'Día de la semana',
  'Day': 'Día',
  'Which Easter': 'Qué Pascua',
  'Western churches': 'Iglesias occidentales',
  'Orthodox churches': 'Iglesias ortodoxas',
  'Which calendar': 'Qué calendario',
  'Month of the {calendar} calendar': 'Mes del calendario {calendar}',
  'Day of that month': 'Día de ese mes',
  'Good Friday is -2 and Easter Monday is 1':
      'El Viernes Santo es -2 y el Lunes de Pascua es 1',
  '0 is the day itself and 1 is the day after':
      '0 es el mismo día y 1 el día siguiente',
  'When it is on a day you do not work': 'Cuando cae en un día que no trabajas',
  'Monday': 'Lunes',
  'Tuesday': 'Martes',
  'Wednesday': 'Miércoles',
  'Thursday': 'Jueves',
  'Friday': 'Viernes',
  'Saturday': 'Sábado',
  'Sunday': 'Domingo',
  'January': 'Enero',
  'February': 'Febrero',
  'March': 'Marzo',
  'April': 'Abril',
  'May': 'Mayo',
  'June': 'Junio',
  'July': 'Julio',
  'August': 'Agosto',
  'September': 'Septiembre',
  'October': 'Octubre',
  'November': 'Noviembre',
  'December': 'Diciembre',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the receipt showed.':
      'Cuánto vale un {currency} en la moneda de este libro. El motor convierte a este tipo y guarda lo que mostraba el recibo.',
  'Rent, fuel, airtime, wages, bank charges: the costs of being open that are not stock and not a supplier\'s bill.':
      'Alquiler, combustible, saldo del móvil, salarios, comisiones bancarias: los gastos de estar abierto que no son existencias ni factura de proveedor.',
  'This Book\'s own money': 'La moneda de este libro',
  'A few words for whoever reads the ledger.':
      'Unas palabras para quien lea el mayor.',
  'Change': 'Cambiar',
  'Comes out of what was spent rather than being added to it, so the same amount is reclaimed as was charged.':
      'Sale de lo gastado en lugar de sumarse, para recuperar el mismo importe que se cobró.',
  'Has it been paid?': '¿Se ha pagado?',
  'Not paid yet: it is owed': 'Aún no pagada: se debe',
  'Notes (if any)': 'Notas (si hay)',
  'Paid moves the account it left. Not yet paid is owed instead, and touches no cash.':
      'Pagada, mueve la cuenta de la que salió. Aún no pagada, se debe y no toca la caja.',
  'Rate on the day it was spent': 'Tipo del día del gasto',
  'Spent on': 'Gastado el',
  'Tax inside that figure (if any)': 'Impuesto incluido en esa cifra (si hay)',
  'The account that money sits in': 'La cuenta donde está ese dinero',
  'The chart of accounts could not be read, so the accounts to choose from are not here: {readerror}':
      'No se pudo leer el plan de cuentas, así que las cuentas para elegir no están aquí: {readerror}',
  'The figure on the receipt, tax included.':
      'La cifra del recibo, impuestos incluidos.',
  'The landlord, the filling station, the bank.':
      'El casero, la gasolinera, el banco.',
  'The receipt or voucher number, so it cannot be entered twice.':
      'El número del recibo o comprobante, para que no se pueda registrar dos veces.',
  'What it was for (if any)': 'Para qué fue (si hay)',
  'What the cost was': 'Cuál fue el gasto',
  'What the ledger credits when the money leaves.':
      'Lo que el mayor abona cuando sale el dinero.',
  'What this will write': 'Lo que esto escribirá',
  'What was spent': 'Lo que se gastó',
  'Where this expense lands in the accounts.':
      'Dónde queda este gasto en las cuentas.',
  'Which money it was spent in': 'En qué moneda se gastó',
  'Which tax account': 'Qué cuenta de impuestos',
  'Who it was paid to (if any)': 'A quién se pagó (si hay)',
  'Your reference for this expense': 'Tu referencia para este gasto',
  'Say what one {currency} is worth in this Book\'s money, so the cost is carried at a figure the books can use.':
      'Di cuánto vale un {currency} en la moneda de este libro, para que el gasto quede en una cifra que los libros puedan usar.',
  'This Book has more than one account for tax, so say which one this cost\'s tax belongs in.':
      'Este libro tiene más de una cuenta de impuestos, así que di a cuál pertenece el impuesto de este gasto.',
  'Give the expense a reference of your own, so the same one cannot be recorded twice.':
      'Da al gasto una referencia tuya, para que no se pueda registrar dos veces.',
  'Record the expense': 'Registrar el gasto',
  'Say what was actually spent, which is the figure on the receipt.':
      'Di lo que se gastó de verdad, que es la cifra del recibo.',
  'Say which account in the chart the money sits in, so the payment is posted against it as well as recorded in the cash book.':
      'Di en qué cuenta del plan está el dinero, para que el pago se asiente en ella además de anotarse en el libro de caja.',
  'Say which account the cost belongs in, so it shows in the right part of the accounts.':
      'Di a qué cuenta pertenece el gasto, para que aparezca en la parte correcta de las cuentas.',
  'The cost goes into the accounts and what the business owes goes up by the same. No cash or bank account is touched, because nothing has been paid yet.':
      'El gasto entra en las cuentas y lo que debe la empresa sube lo mismo. No se toca ninguna caja ni cuenta bancaria, porque aún no se ha pagado nada.',
  'The cost goes into the accounts, the tax inside it goes to its own account to be reclaimed, and the money the business holds falls by what was spent. The cash book and the ledger are written together.':
      'El gasto entra en las cuentas, el impuesto incluido va a su propia cuenta para recuperarse, y el dinero de la empresa baja lo gastado. El libro de caja y el mayor se escriben juntos.',
  'The tax cannot be bigger than what was spent.':
      'El impuesto no puede ser mayor que lo gastado.',
  'Recording…': 'Registrando…',
  'A customer is added here, or by naming one while raising an invoice.':
      'Un cliente se añade aquí, o nombrándolo al emitir una factura.',
  'Add a customer': 'Añadir un cliente',
  'Address (optional)': 'Dirección (opcional)',
  'Cannot remove {name}': 'No se puede quitar a {name}',
  'Change details': 'Cambiar los datos',
  'Email (optional)': 'Correo (opcional)',
  'Keep them': 'Conservarlo',
  'More for {name}': 'Más para {name}',
  'Nobody is on the books yet.': 'Aún no hay nadie en los libros.',
  'Remove {name}?': '¿Quitar a {name}?',
  'Tap a customer for their account. A name can be corrected here; a customer with invoices stays, because their invoices point at them.':
      'Toca un cliente para ver su cuenta. Un nombre se puede corregir aquí; un cliente con facturas se queda, porque sus facturas lo señalan.',
  'They have never been billed, so nothing is lost. Any invoice raised against them later would name a new customer.':
      'Nunca se le ha facturado, así que no se pierde nada. Una factura emitida más tarde a su nombre nombraría a un cliente nuevo.',
  '{name} is off the books.': '{name} salió de los libros.',
  '{name} is on the books.': '{name} está en los libros.',
  '{name} is updated.': '{name} se actualizó.',
  'Your customers': 'Tus clientes',
  'A customer needs a name.': 'Un cliente necesita un nombre.',
  'Bought on': 'Comprado el',
  'By kind': 'Por tipo',
  'Code': 'Código',
  'Delivery van': 'Furgoneta de reparto',
  'Head office': 'Sede central',
  'Kind': 'Tipo',
  'Nothing is on the register yet': 'Aún no hay nada en el registro',
  'Rate a year (optional)': 'Tipo anual (opcional)',
  'Record a purchase': 'Registrar una compra',
  'Record a vehicle, a machine or a computer and the register will write it off a month at a time, so what the business is worth stays honest.':
      'Registra un vehículo, una máquina o un ordenador y el registro lo amortizará mes a mes, para que el valor de la empresa siga siendo honesto.',
  'The register writes it off over the years you will use it, a month at a time.':
      'El registro lo amortiza durante los años que lo usarás, mes a mes.',
  'These have no useful life recorded, so nothing is being written off them: {names}. Open each one and give it a life.':
      'Estos no tienen vida útil registrada, así que no se amortiza nada: {names}. Abre cada uno y dale una vida útil.',
  'VEH-001': 'VEH-001',
  'What it cost': 'Cuánto costó',
  'What it is': 'Qué es',
  'What you hold': 'Lo que tienes',
  'Where it is kept (optional)': 'Dónde se guarda (opcional)',
  'Worth at the end': 'Valor al final',
  'Worth now': 'Valor actual',
  'Written off': 'Amortizado',
  'Years it will be used': 'Años de uso',
  '1 thing held, bought for {cost}, with {off} written off so far.':
      '1 bien en propiedad, comprado por {cost}, con {off} amortizados hasta ahora.',
  '{count} things held, bought for {cost}, with {off} written off so far.':
      '{count} bienes en propiedad, comprados por {cost}, con {off} amortizados hasta ahora.',
  'A share of what is left each year, so the charges are bigger now and smaller later. Leave the rate empty to use its life.':
      'Una parte de lo que queda cada año, así que los cargos son mayores ahora y menores después. Deja el tipo vacío para usar su vida útil.',
  'Charged for the time you have actually held it, so the month it arrived is charged only for the days from then.':
      'Se carga por el tiempo que realmente lo has tenido, así que el mes en que llegó solo cuenta desde ese día.',
  'Record it': 'Registrarlo',
  'The same every month: what it cost, less what it will be worth at the end, spread over the months you will use it.':
      'Lo mismo cada mes: lo que costó, menos lo que valdrá al final, repartido entre los meses que lo usarás.',
  'Type the cost as a figure, like 4500.00.':
      'Escribe el coste en cifras, por ejemplo 4500.00.',
  'Type the rate as a percentage a year, like 25, or leave it empty to use the life.':
      'Escribe el tipo como porcentaje anual, por ejemplo 25, o déjalo vacío para usar la vida útil.',
  'Type the years it will be used as a number.':
      'Escribe los años de uso como número.',
  'Type what it will be worth at the end as a figure.':
      'Escribe en cifras cuánto valdrá al final.',
  'of {cost}': 'de {cost}',
  'the register of things you own': 'el registro de tus bienes',
  '{count} more on the register have been sold or scrapped, and are listed below.':
      'Otros {count} del registro se vendieron o se desecharon, y aparecen abajo.',
  'bought {day}': 'comprado el {day}',
  'Buildings': 'Edificios',
  'Machinery': 'Maquinaria',
  'Equipment': 'Equipo',
  'Vehicles': 'Vehículos',
  'Furniture': 'Mobiliario',
  'Computers': 'Ordenadores',
  'Land': 'Terrenos',
  'Other': 'Otro',
  'The same every month': 'Lo mismo cada mes',
  'A share of what is left': 'Una parte de lo que queda',
  'For the time it was held': 'Por el tiempo que se tuvo',
  'Anything to note (optional)': 'Algo que anotar (opcional)',
  'Charge it': 'Cargarlo',
  'Charge {month}?': '¿Cargar {month}?',
  'Given away': 'Regalado',
  'How it went': 'Cómo se fue',
  'Nothing has been charged yet.': 'Aún no se ha cargado nada.',
  'On': 'El',
  'Record that it is gone': 'Registrar que ya no está',
  'Scrapped': 'Desechado',
  'Sold': 'Vendido',
  'The months charged': 'Los meses cargados',
  'This asset is not on the register.': 'Este bien no está en el registro.',
  'This month': 'Este mes',
  'What it cost, and what is left': 'Lo que costó, y lo que queda',
  'What it fetched': 'Lo que se obtuvo',
  'Writing an asset off is not the same as paying for it. The depreciation entry belongs in Accounting, where the month is closed.':
      'Amortizar un bien no es lo mismo que pagarlo. El asiento de amortización corresponde a Contabilidad, donde se cierra el mes.',
  '{month} charged and recorded.': '{month} cargado y registrado.',
  'Charge {amount} for {month}': 'Cargar {amount} por {month}',
  'It is down to what it was expected to be worth at the end, so there is nothing left to write off.':
      'Ya bajó a lo que se esperaba que valiera al final, así que no queda nada por amortizar.',
  'It is worth {amount} in the books today.':
      'Vale {amount} en los libros hoy.',
  'No useful life was recorded, so the register writes nothing off this. It will sit at what it cost for ever.':
      'No se registró vida útil, así que el registro no amortiza nada. Se quedará en su coste para siempre.',
  'One thing you own': 'Un bien que tienes',
  'That is {amount} less than it is worth, so the books will show a loss.':
      'Son {amount} menos de lo que vale, así que los libros mostrarán una pérdida.',
  'That is {amount} more than it is worth, so the books will show a gain.':
      'Son {amount} más de lo que vale, así que los libros mostrarán una ganancia.',
  'This one has been sold or scrapped, so nothing more is written off it.':
      'Este se vendió o se desechó, así que no se amortiza nada más.',
  'Type what it fetched as a figure, or 0.':
      'Escribe en cifras lo que se obtuvo, o 0.',
  'Type what it fetched as a figure, to see the gain or the loss.':
      'Escribe en cifras lo que se obtuvo para ver la ganancia o la pérdida.',
  'left {amount}': 'quedan {amount}',
  'this asset': 'este bien',
  '{amount} comes off what it is worth, leaving {left}.':
      '{amount} sale de su valor, quedando {left}.',
  '{month} has already been charged. The next month to charge is {next}.':
      '{month} ya se cargó. El próximo mes a cargar es {next}.',
  '{month} is charged': '{month} está cargado',
  '{month} would take {amount} off what it is worth.':
      '{month} restaría {amount} de su valor.',
  'Bought for': 'Comprado por',
  'Written off so far': 'Amortizado hasta ahora',
  'Expected at the end': 'Previsto al final',
  'This one was registered without a date it arrived, so the time it has been held cannot be counted.':
      'Este se registró sin fecha de llegada, así que no se puede contar el tiempo que se ha tenido.',
  'No useful life was recorded, so a charge by time has no rate to work from.':
      'No se registró vida útil, así que un cargo por tiempo no tiene tipo del que partir.',
  'Give the supplier\'s own reference for this purchase, so the same one cannot be entered twice by accident.':
      'Da la referencia del proveedor para esta compra, para que no se registre dos veces por error.',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the supplier showed.':
      'Cuánto vale un {currency} en la moneda de este libro. El motor convierte a este tipo y guarda lo que mostraba el proveedor.',
  'Say what one {currency} is worth in this Book\'s money, so the cost comes back out at a figure the books can use.':
      'Di cuánto vale un {currency} en la moneda de este libro, para que el coste salga en una cifra que los libros puedan usar.',
  'Say what one {currency} is worth in this Book\'s money, so the stock is carried at a figure the books can use.':
      'Di cuánto vale un {currency} en la moneda de este libro, para que las existencias queden en una cifra que los libros puedan usar.',
  'Say what the purchase came to, which is the figure on the supplier\'s document.':
      'Di a cuánto ascendió la compra, que es la cifra del documento del proveedor.',
  'The supplier\'s own number on the document.':
      'El número del propio proveedor en el documento.',
  'The supplier\'s own number on the purchase.':
      'El número del propio proveedor en la compra.',
  'The suppliers could not be read, so type the supplier\'s id instead: {readerror}':
      'No se pudieron leer los proveedores, así que escribe el identificador del proveedor: {readerror}',
  'A discount bigger than the purchase would leave nothing to pay for the stock.':
      'Un descuento mayor que la compra no dejaría nada que pagar por las existencias.',
  'Accounts payable goes down by what the supplier credits back, and purchases returns is credited by the same, so the cost taken in comes back out. No bank or cash account is touched.':
      'Las cuentas por pagar bajan lo que el proveedor abona, y las devoluciones de compras se abonan por lo mismo, así que el coste que entró vuelve a salir. No se toca ninguna caja ni cuenta bancaria.',
  'Comes out of the credit rather than being added to it, so the reclaim is reversed for what was claimed.':
      'Sale del abono en lugar de sumarse, para que la recuperación se revierta por lo reclamado.',
  'Damaged, wrong item, short delivery, and so on.':
      'Dañado, artículo equivocado, entrega incompleta, etc.',
  'Discount (if any)': 'Descuento (si hay)',
  'Give this return a reference of your own, so the same one cannot be entered twice by accident.':
      'Da a esta devolución una referencia tuya, para que no se registre dos veces por error.',
  'Payable by': 'A pagar antes del',
  'Rate on the day of the purchase': 'Tipo del día de la compra',
  'Rate on the day of the return': 'Tipo del día de la devolución',
  'Say what the supplier is crediting back, which is the figure on their credit note.':
      'Di cuánto abona el proveedor, que es la cifra de su nota de crédito.',
  'Say which supplier the goods went back to, so what they owe back is against a name rather than nobody.':
      'Di a qué proveedor se devolvió la mercancía, para que lo que debe quede a nombre de alguien.',
  'Say which supplier the stock came from, so the money owed is against a name rather than nobody.':
      'Di de qué proveedor vinieron las existencias, para que el dinero debido quede a nombre de alguien.',
  'Sent back on': 'Devuelto el',
  'So the same return cannot be recorded twice.':
      'Para que la misma devolución no se registre dos veces.',
  'Stock, or inventory, goes up. Accounts payable goes up by the same. No bank or cash account is touched.':
      'Las existencias suben. Las cuentas por pagar suben lo mismo. No se toca ninguna caja ni cuenta bancaria.',
  'Supplier already on the books': 'Proveedor ya en los libros',
  'Supplier': 'Proveedor',
  'Tax (if any)': 'Impuesto (si hay)',
  'The figure on the document, in the money it was raised in.':
      'La cifra del documento, en la moneda en que se emitió.',
  'The gross figure on their credit note, in the money it was raised in.':
      'La cifra bruta de su nota de crédito, en la moneda en que se emitió.',
  'The purchase it reverses (if known)':
      'La compra que revierte (si se conoce)',
  'The stock arrives and the supplier is owed. Nothing leaves the bank, so this is not a payment.':
      'Las existencias llegan y se le debe al proveedor. No sale nada del banco, así que esto no es un pago.',
  'The stock goes back and the supplier owes you what it credits. No money arrives with this, so nothing is recorded against the bank.':
      'Las existencias vuelven y el proveedor te debe lo que abona. No llega dinero con esto, así que no se registra nada en el banco.',
  'The tax cannot be bigger than the credit it came out of.':
      'El impuesto no puede ser mayor que el abono del que sale.',
  'Their reference': 'Su referencia',
  'What it came to': 'A cuánto ascendió',
  'What they are crediting back': 'Lo que abonan',
  'Which money it was raised in': 'En qué moneda se emitió',
  'Which money the credit is in': 'En qué moneda está el abono',
  'Who the goods went back to, and who owes you.':
      'A quién se devolvió la mercancía, y quién te debe.',
  'Who the stock came from, and who is now owed.':
      'De quién vinieron las existencias, y a quién se debe ahora.',
  'Why it went back (if any)': 'Por qué se devolvió (si hay)',
  'Your reference for this return': 'Tu referencia para esta devolución',
  '{name} · {owed} owed': '{name} · {owed} adeudado',
  'No date agreed': 'Sin fecha acordada',
  'Record the purchase': 'Registrar la compra',
  'Record the return': 'Registrar la devolución',
  'How much one {currency} is worth in this Book\'s money. The engine converts at this rate and keeps what the customer was shown.':
      'Cuánto vale un {currency} en la moneda de este libro. El motor convierte a este tipo y guarda lo que se mostró al cliente.',
  'Say what one {currency} is worth in this Book\'s money, so the sale comes back out at a figure the books can use.':
      'Di cuánto vale un {currency} en la moneda de este libro, para que la venta salga en una cifra que los libros puedan usar.',
  'The customers could not be read, so type the customer\'s id instead: {readerror}':
      'No se pudieron leer los clientes, así que escribe el identificador del cliente: {readerror}',
  'A document carries no tax until one is chosen, and a tax posted under a rate keeps that rate when the rate changes.':
      'Un documento no lleva impuesto hasta que se elige uno, y un impuesto asentado a un tipo conserva ese tipo cuando cambia.',
  'A tax to charge': 'Un impuesto que cobrar',
  'Account it posts to': 'Cuenta en la que se asienta',
  'Add a tax': 'Añadir un impuesto',
  'Both': 'Ambos',
  'Came back on': 'Devuelto el',
  'Charged after': 'Cobrado después de',
  'Charged on': 'Cobrado sobre',
  'Comes out of the credit rather than being added to it, so the same tax is reversed as was charged.':
      'Sale del abono en lugar de sumarse, para que se revierta el mismo impuesto que se cobró.',
  'Customer already on the books': 'Cliente ya en los libros',
  'Damaged, wrong item, not what was ordered, and so on.':
      'Dañado, artículo equivocado, no era lo pedido, etc.',
  'Fill in the usual taxes': 'Rellenar los impuestos habituales',
  'Give the tax a name, like VAT.': 'Da un nombre al impuesto, como IVA.',
  'Give the tax a percentage.': 'Da un porcentaje al impuesto.',
  'It applies from {today}.': 'Se aplica desde el {today}.',
  'Leave this alone unless the percentage should be worked out on top of another tax.':
      'Deja esto como está salvo que el porcentaje deba calcularse sobre otro impuesto.',
  'Not in force on this day.': 'No está en vigor este día.',
  'Percentage': 'Porcentaje',
  'Purchases': 'Compras',
  'Right': 'De acuerdo',
  'Sales returns goes up by the credit, and accounts receivable comes down by the same, so what the customer owes falls. Any tax inside the credit leaves the expense it was charged to and the liability it was owed to. No bank or cash account is touched.':
      'Las devoluciones de ventas suben por el abono y las cuentas por cobrar bajan lo mismo, así que lo que debe el cliente baja. Cualquier impuesto incluido en el abono sale de la cuenta donde se cargó y de la deuda donde estaba. No se toca ninguna caja ni cuenta bancaria.',
  'Sales': 'Ventas',
  'Save this tax': 'Guardar este impuesto',
  'Say what is being credited back, which is the figure on the credit note.':
      'Di lo que se abona, que es la cifra de la nota de crédito.',
  'Say which account it posts to, or it cannot be charged.':
      'Di en qué cuenta se asienta, o no se podrá cobrar.',
  'Say which customer sent the goods back, so what they owe is reduced against a name rather than nobody.':
      'Di qué cliente devolvió la mercancía, para que lo que debe baje a nombre de alguien.',
  'That is more than {invoice} was billed at ({total}). A bigger credit would leave the customer owing less than nothing.':
      'Es más de lo que se facturó en {invoice} ({total}). Un abono mayor dejaría al cliente debiendo menos que nada.',
  'The gross figure on the credit note, in the money it was raised in.':
      'La cifra bruta de la nota de crédito, en la moneda en que se emitió.',
  'The gross figure on the credit note. {invoice} was billed at {total}.':
      'La cifra bruta de la nota de crédito. {invoice} se facturó por {total}.',
  'The invoice it reverses (if known)':
      'La factura que revierte (si se conoce)',
  'The sale is taken back and the customer owes less. No money goes out with this, so nothing is recorded against the bank.':
      'La venta se anula y el cliente debe menos. No sale dinero con esto, así que no se registra nada en el banco.',
  'The taxes this Book charges': 'Los impuestos que cobra este libro',
  'This tax was not saved': 'Este impuesto no se guardó',
  'VAT': 'IVA',
  'VAT, withholding on contracts, and named zero-rated and exempt entries, on the accounts this Book already has. Nothing is overwritten, and no rate changes by itself later.':
      'El IVA, la retención en contratos y líneas con nombre de tipo cero y exentas, en las cuentas que este libro ya tiene. No se sobrescribe nada y ningún tipo cambia solo más adelante.',
  'What is being credited back': 'Lo que se abona',
  'Who sent the goods back, and who owes less.':
      'Quién devolvió la mercancía, y quién debe menos.',
  'Why it came back (if any)': 'Por qué se devolvió (si hay)',
  '{invoicenumber} is settled. The sale itself posts in Journal entries.':
      '{invoicenumber} está saldada. La venta en sí se contabiliza en Asientos.',
  '{amount} recorded. {outstanding} still to come in.':
      '{amount} registrado. {outstanding} aún por cobrar.',
  '{value} is in {description}. Its ledger entry is one tap on that receipt.':
      '{value} está en {description}. Su asiento está a un toque en ese recibo.',
  'This Book\'s chart has no Accounts Receivable account, so the sale cannot be posted from here. Add one in Chart of accounts.':
      'El plan de este libro no tiene cuenta de Cuentas por cobrar, así que la venta no puede contabilizarse aquí. Añada una en Plan de cuentas.',
  'This Book\'s chart has no Sales account, so the sale cannot be posted from here. Add one in Chart of accounts.':
      'El plan de este libro no tiene cuenta de Ventas, así que la venta no puede contabilizarse aquí. Añada una en Plan de cuentas.',
  'Post the sale': 'Contabilizar la venta',
  'Dr {accountnumber} {accountname}  {value}':
      'Debe {accountnumber} {accountname}  {value}',
  'Cr {accountnumber} {accountname}  {value}':
      'Haber {accountnumber} {accountname}  {value}',
  '{value} is what the customer pays. Any tax is taken out of it and each tax goes to its own account.':
      '{value} es lo que paga el cliente. Los impuestos se descuentan y cada uno va a su propia cuenta.',
  'The taxes this Book charges could not be read, so this sale will be posted without tax. {taxtrouble}':
      'No se pudieron leer los impuestos que cobra este libro, así que esta venta se contabilizará sin impuesto. {taxtrouble}',
  'Reference {invoicenumber}. Posted entries are corrected by reversing them, never edited.':
      'Referencia {invoicenumber}. Los asientos contabilizados se corrigen revirtiéndolos, nunca editándolos.',
  '{invoicenumber} is in the ledger, carried at {totalamount} in this Book\'s money.':
      '{invoicenumber} está en el mayor, registrada por {totalamount} en la moneda de este libro.',
  '{invoicenumber} is in the ledger.': '{invoicenumber} está en el mayor.',
  'Record a payment': 'Registrar un pago',
  'Settled': 'Saldada',
  '{value} still to come in': '{value} aún por cobrar',
  'Raised {invoicedate} · due {duedate}':
      'Emitida el {invoicedate} · vence el {duedate}',
  'Money': 'Moneda',
  'Less discount': 'Menos el descuento',
  'Owed': 'Adeudado',
  'Paid': 'Pagado',
  'Still owing': 'Aún adeudado',
  '{description} · {value} at {valuex}': '{description} · {value} a {valuex}',
  'Post the sale to the ledger': 'Contabilizar la venta en el mayor',
  'This sale is in the ledger under reference {invoicenumber}.':
      'Esta venta está en el mayor con la referencia {invoicenumber}.',
  'Dr Accounts Receivable, Cr Sales, for {value}. You will see the entry before it is posted.':
      'Debe Cuentas por cobrar, Haber Ventas, por {value}. Verá el asiento antes de contabilizarlo.',
  'Take this sale back': 'Anular esta venta',
  'Goods come back: the customer is credited {value} in full, and the tax the sale carried leaves its own expense and what you owe.':
      'La mercancía vuelve: se abona al cliente {value} íntegro, y el impuesto de la venta sale de su gasto y de lo que debe.',
  'Recording a payment here is bookkeeping against the invoice. The money reaching the ledger is a journal entry, and this screen writes one through the same route as Accounting does.':
      'Registrar un pago aquí lo anota en la factura. El dinero que llega al mayor es un asiento, y esta pantalla escribe uno por el mismo camino que Contabilidad.',
  '{value} is not in the cash book yet':
      '{value} aún no está en el libro de caja',
  'The invoice knows it was paid. Record where the money went so the cash book knows it too.':
      'La factura sabe que se pagó. Registre adónde fue el dinero para que el libro de caja también lo sepa.',
  'That is not a figure.': 'Eso no es una cifra.',
  'A payment has to be more than nothing.':
      'Un pago tiene que ser mayor que nada.',
  'That is more than the {value} still owing.':
      'Eso es más que los {value} aún adeudados.',
  'Amount received': 'Importe recibido',
  '{value} is still owing on this invoice':
      '{value} aún adeudado en esta factura',
  'Account Type': 'Tipo de cuenta',
  'Account name': 'Nombre de la cuenta',
  'Add a bank account': 'Añadir una cuenta bancaria',
  'Add account': 'Añadir cuenta',
  'Add it to this Book': 'Añadirla a este libro',
  'Add the first account': 'Añadir la primera cuenta',
  'Bank Accounts': 'Cuentas bancarias',
  'Bank account added to this Book.': 'Cuenta bancaria añadida a este libro.',
  'Bank account disconnected.': 'Cuenta bancaria retirada.',
  'Main current account': 'Cuenta corriente principal',
  'Disconnect': 'Retirar',
  'Disconnect bank account?': '¿Retirar la cuenta bancaria?',
  'Last four digits (optional)': 'Últimos cuatro dígitos (opcional)',
  'Name the account as you would on a statement, for example "Main current account". Its statement can then be kept alongside the entries you post. No number longer than its last four digits is ever stored.':
      'Nombre la cuenta como en un extracto, por ejemplo «Cuenta corriente principal». Su extracto puede guardarse junto a los asientos que registra. Nunca se guarda un número más largo que sus cuatro últimos dígitos.',
  'No bank accounts yet': 'Aún no hay cuentas bancarias',
  'The account was not taken off: {reason}': 'La cuenta no se retiró: {reason}',
  'The bank account was not added: {reason}':
      'La cuenta bancaria no se añadió: {reason}',
  'This keeps a named bank account beside a Book, so its statement can be matched with the entries you post. Add one by name; nothing here logs in to your bank, and only the last four digits of a number are ever kept.':
      'Esto guarda una cuenta bancaria con nombre junto a un libro, para conciliar su extracto con los asientos que registra. Añada una por su nombre; nada aquí entra en su banco, y solo se guardan los cuatro últimos dígitos de un número.',
  '{label} will be taken off this Book. Its entries are not touched.':
      '{label} se retirará de este libro. Sus asientos no se tocan.',
  'Name the account': 'Ponga nombre a la cuenta',
  'Code, such as 1100': 'Código, por ejemplo 1100',
  'Group your accounts the way you want to read them, such as Current assets under Assets.':
      'Agrupe sus cuentas como quiera leerlas, por ejemplo Activos corrientes dentro de Activos.',
  'In no group': 'En ningún grupo',
  'Make a group': 'Crear un grupo',
  'Make the group': 'Crear el grupo',
  'Name, such as Current assets': 'Nombre, por ejemplo Activos corrientes',
  'Put {account} in': 'Poner {account} en',
  'Remove {name}': 'Quitar {name}',
  'Under no other group': 'Dentro de ningún otro grupo',
  'Under {code} {name}': 'Dentro de {code} {name}',
  'Total {net}': 'Total {net}',
  'Total {net}. Accounts: {accounts}': 'Total {net}. Cuentas: {accounts}',
  'This discount was not saved': 'Este descuento no se guardó',
  'Add a discount': 'Añadir un descuento',
  'A discount is a percentage or a sum of money. It can be given on every invoice it fits, or offered and taken only when somebody asks for it, and it can be for every customer or only the ones you name.':
      'Un descuento es un porcentaje o una suma de dinero. Puede aplicarse en cada factura que le corresponda, u ofrecerse y aplicarse solo cuando alguien lo pide, y puede ser para todos los clientes o solo los que nombre.',
  'A discount comes off before tax, so the customer is taxed on what they pay. An invoice keeps the discount it was raised with, even if the rule changes later.':
      'Un descuento se aplica antes del impuesto, así que el cliente tributa por lo que paga. Una factura conserva el descuento con que se emitió, aunque la regla cambie después.',
  'Give the discount a name.': 'Ponga nombre al descuento.',
  'This Book already has a discount called {name}. Give this one a different name.':
      'Este libro ya tiene un descuento llamado {name}. Dé otro nombre a este.',
  'Say the percentage it takes off, like 10.':
      'Indique el porcentaje que descuenta, por ejemplo 10.',
  'Say the sum of money it takes off, like 250.00.':
      'Indique la suma que descuenta, por ejemplo 250.00.',
  'Say the day it starts applying, like 2026-01-01.':
      'Indique el día en que empieza a aplicarse, por ejemplo 2026-01-01.',
  'Say the day it stops applying, like 2026-12-31. Every discount runs from a day to a day.':
      'Indique el día en que deja de aplicarse, por ejemplo 2026-12-31. Cada descuento va de un día a otro.',
  'Name the customers this discount is for, or make it for every customer.':
      'Nombre los clientes a los que se destina este descuento, o hágalo para todos los clientes.',
  'A new discount': 'Un descuento nuevo',
  'Trade terms': 'Condiciones comerciales',
  'A percentage': 'Un porcentaje',
  'A sum of money': 'Una suma de dinero',
  'Given automatically': 'Aplicado automáticamente',
  'Comes off every invoice it fits, without anyone asking.':
      'Se aplica a cada factura que le corresponde, sin que nadie lo pida.',
  'Offered on an invoice, and taken only when somebody asks for it.':
      'Se ofrece en una factura, y se aplica solo cuando alguien lo pide.',
  'For every customer': 'Para todos los clientes',
  'Any customer who is invoiced takes it.':
      'Cualquier cliente facturado lo recibe.',
  'Only the customers named below take it.':
      'Solo lo reciben los clientes nombrados abajo.',
  'Customers': 'Clientes',
  'ACME-1, OTHER-2': 'ACME-1, OTRO-2',
  'Only once an invoice reaches': 'Solo cuando una factura llega a',
  'leave empty for every invoice': 'déjelo vacío para todas las facturas',
  'Starts applying': 'Empieza a aplicarse',
  'Stops applying': 'Deja de aplicarse',
  'Every discount runs from a day to a day.':
      'Cada descuento va de un día a otro.',
  'The engine decides the figure, and says why not when it refuses.':
      'El motor decide la cifra, y dice por qué cuando la rechaza.',
  'A new account, {name}, was opened for this and marked provisional. You can rename it or move its balance later.':
      'Se abrió una cuenta nueva, {name}, para esto y se marcó como provisional. Puede renombrarla o mover su saldo más adelante.',
  'This opens a new account, {name}, marked provisional. You can rename it or move its balance later.':
      'Esto abre una cuenta nueva, {name}, marcada como provisional. Puede renombrarla o mover su saldo más adelante.',
};
