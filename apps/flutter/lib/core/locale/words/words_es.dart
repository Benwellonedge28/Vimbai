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
};
