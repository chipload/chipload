# The property forms: an operation, the job settings, tools, DXFs, pictures, texts, parts (crates/chipload-gui/src/app/forms/).

# Depths, shared by the operations. "Through": a button that sets the end depth through the stock.
forms-start-depth = Prof. inicial
forms-start-depth-hover = Dónde empieza el corte, medido hacia abajo desde la cara superior del material
forms-end-depth = Prof. final
forms-end-depth-hover = Dónde termina el corte, medido hacia abajo desde la cara superior del material
forms-groove-width = Ancho de ranura
forms-groove-width-hover = Con una fresa en V: qué ancha es la ranura en la superficie. Cambiarlo fija la profundidad final.
forms-through = Pasante
forms-through-hover = Cortar atravesando el material: la profundidad final es su espesor más la profundidad por debajo, y sigue al espesor cuando cambia
forms-through-below = Bajo el material
forms-through-below-hover = Cuánto baja el corte por debajo de la cara inferior del material, en el tablero de sacrificio. El material de la sujeción fija el máximo ({ $depth })
forms-oversize = Holgura
forms-oversize-disabled = Un contorneado sobre la línea no tiene lado en el que cortar más
forms-step-down = Prof. de pasada
# Indented under "Passes": the depth of each pass.

# Cutting direction (milling).
forms-direction = Sentido
forms-climb = en concordancia
forms-conventional = en oposición

# Tabs' sloped sides.
forms-flank-angle = ángulo del flanco
forms-flank-angle-hover = Cuánta pendiente tienen los lados del puente desde su cara superior plana. 90° es un puente recto: la herramienta sube y baja en vertical. Por debajo de eso la herramienta sigue la pendiente, así que nunca penetra en vertical tras un puente. Bajar por un flanco es una rampa: con una herramienta que no corta al centro, no más inclinada que el ángulo de rampa.
forms-flank-straight = recto
forms-flank-feet = base { $length } a cada lado

# How the tool goes down into the material.
forms-entry = Entrada
forms-entry-hover = Cómo baja la herramienta al material. Una rampa baja a lo largo de la trayectoria (un contorneado baja en espiral por su anillo, un seguir trayectoria baja yendo y viniendo, una cajera sale en rampa y vuelve), una hélice (cajeras) alrededor de un pequeño círculo, así que la herramienta no necesita cortar al centro; ambas usan el avance de corte.
forms-entry-plunge = penetración recta
forms-entry-ramp = rampa
forms-entry-helix = hélice
forms-entry-ramp-summary = rampa { $angle }
forms-entry-helix-summary = hélice r { $radius }, { $angle }
forms-entry-with-lead = { $entry }, aproximación { $radius }
forms-helix-radius = radio de hélice
forms-helix-radius-hover = Del círculo que sigue el centro de la herramienta: menor que el radio de la herramienta, para que no quede un núcleo en pie
forms-ramp-angle-sub = ángulo de rampa
forms-ramp-angle = Ángulo de rampa
forms-ramp-angle-hover = La herramienta baja en espiral a lo largo del contorno, nunca con más pendiente que esta y nunca más de una profundidad de pasada por vuelta: sin penetración vertical en la pieza. Cada pasada baja con este ángulo y luego sigue a nivel; un ángulo mayor acorta la rampa.

# The operation kinds, in the form's title.
forms-kind-profile = Contorneado
forms-kind-pocket = Cajera
forms-kind-vcarve = Tallado en V
forms-kind-path = Seguir trayectoria
forms-kind-chamfer = Chaflán
forms-kind-holes = Taladros
forms-kind-surface = Planeado
forms-kind-relief = Relieve
forms-operation-number = Operación { $number }

forms-name = Nombre
forms-geometry = Geometría
forms-whole-stock = Todo el material en bruto
forms-whole-stock-hover = Un planeado cubre todo el material en bruto, una sola vez, haya las instancias que haya
forms-use-selection = Usar selección
forms-use-selection-count = Usar selección ({ $count })
forms-use-selection-hover = Sustituir por los contornos seleccionados en el lienzo.
forms-use-selection-disabled = Selecciona contornos en el lienzo primero

# A profile's side of the line.
forms-side = Lado
forms-side-inside = interior
forms-side-outside = exterior
forms-side-on = sobre la línea
forms-side-choose = — elegir —

# Section titles and their folded summaries. "Cut": how the operation cuts (noun).
forms-section-cut = Corte
forms-profile-cut-summary = { $start }–{ $end } { $unit }, pasadas de { $step } { $unit }, { $direction }, rampa en espiral { $ramp }°
forms-pocket-cut-summary = { $start }–{ $end } { $unit }, pasadas de { $step } { $unit }, { $direction }
forms-path-cut-summary = { $start }–{ $end } { $unit }, pasadas de { $step } { $unit }, sobre la línea
forms-chamfer-side-hover = Dónde está el desperdicio: fuera de la forma (contorno de una pieza) o dentro (borde de un agujero o de una cajera)
forms-chamfer-cut-summary = { $width } de ancho, { $depth } de hondo, { $direction }
forms-chamfer-width = Ancho
forms-chamfer-width-hover = El ancho del chaflán en la superficie, desde la línea hacia la pieza. El flanco de la fresa en V va sobre la línea y su punta queda en el desperdicio
forms-chamfer-depth = Profundidad
forms-chamfer-depth-value = { $depth } con la fresa de { $angle }°
forms-chamfer-needs-vbit = necesita una fresa en V con ángulo
forms-chamfer-start-hover = Dónde está la arista, bajando desde la cara superior: 0 para la cara superior, más para la arista de un escalón cortado antes
forms-chamfer-passes = En pasadas
forms-chamfer-passes-hover = No: todo el chaflán en una pasada. Sí: pasadas iguales no más hondas que esto
forms-surface-cut-summary = { $start }–{ $end } { $unit }, pasadas de { $step } { $unit }, paso lateral { $stepover } × D
forms-relief-cut-summary = { $start }–{ $end } { $unit }, líneas a { $angle }°, paso lateral { $stepover } × D
forms-relief-angle = Líneas a
forms-relief-zigzag = Ida y vuelta
forms-vcarve-cut-one-pass = desde { $start }, como máximo { $end } de profundidad, una pasada
forms-vcarve-cut-passes = desde { $start }, como máximo { $end } de profundidad, { $count } pasadas

# A pocket's clearing, in rings.
forms-section-clearing = Vaciado
forms-clearing-summary = anillos, paso lateral { $stepover } × D
forms-clearing-summary-rest = anillos, paso lateral { $stepover } × D, restos tras T{ $tool }
forms-stepover = Paso lateral
forms-stepover-hover = Cuánto avanza cada anillo, como fracción del diámetro de la herramienta
forms-surface-stepover-hover = Cuánto se desplaza cada pasada, como fracción del diámetro de la herramienta
forms-surface-end-depth-hover = Cuánto se rebaja de la parte superior, medido hacia abajo desde la cara superior del material
forms-surface-margin = Margen
forms-surface-margin-hover = Cuánto se extiende el área planeada más allá de las formas seleccionadas: el radio de la herramienta alcanza sus esquinas
forms-section-entry-lead = Entrada y aproximación
forms-section-entry = Entrada

# V-carving.
forms-vcarve-start-depth-hover = La superficie tallada, medida hacia abajo desde la cara superior del material (0: la cara superior; más para tallar en el fondo de una cajera)
forms-vcarve-end-depth-hover = Lo más hondo que llega la punta, desde la cara superior del material (end_depth en el archivo). Los trazos más anchos se tallan hasta ahí y se informa de ellos
forms-vcarve-passes-hover = Cuántas pasadas hasta la profundidad final. Cada una quita lo mismo que las demás, por eso se hacen menos profundas al bajar
forms-vcarve-pass-depths = a { $depths }
forms-passes = Pasadas
forms-passes-hover = Cuántas pasadas da esta profundidad de pasada hasta la profundidad final, todas igual de hondas. Cambiarlo fija la profundidad de pasada
forms-depth-passes = Pasadas en profundidad
forms-depth-passes-hover = Cómo se reparte la profundidad en pasadas: carga igual (cada pasada quita lo mismo que las demás, por eso se hacen menos profundas al bajar) o una profundidad de pasada normal (pasos iguales, como en un vaciado; cada pasada quita más que la anterior)
forms-depth-passes-equal-load = Carga igual
forms-vcarve-step-down-hover = Lo más que baja cada pasada. Las pasadas son iguales, la última en la profundidad final
forms-ignore-kinks = Ignorar quiebros
forms-ignore-kinks-hover = Las esquinas donde el contorno gira menos que este ángulo no tienen rama de la línea central, así la fresa en V no sube a cada quiebro de una curva. A 20° un quiebro deja como mucho unas centésimas de milímetro; 0° talla cada esquina
forms-section-plug = Tapón
forms-plug-summary = contorno a { $start }, holgura de cola { $gap }
forms-plug-start = Profundidad inicial del tapón
forms-plug-start-hover = A qué profundidad está el contorno del tapón en su tablero: su cara queda así de honda en el cajeado. Mayor que la profundidad inicial, menor que la final
forms-plug-gap = Holgura de cola
forms-plug-gap-hover = Cuánto más hondo que su contorno se talla el tablero: la profundidad final menos la inicial del tapón. El dorso del tapón queda así de alto sobre la base

# The operation's tool. "T3" is tool number 3.
forms-tool = Herramienta
forms-tool-not-in-project = T{ $tool } (no está en el proyecto)
forms-from-library = De tu biblioteca:
forms-use-cutting-values = Usar los valores de corte de la herramienta
forms-use-cutting-values-hover = De la biblioteca: avance { $feed } / penetración { $plunge } { $feed_unit }, prof. de pasada { $step_down }, paso lateral { $stepover }

forms-section-feeds = Avances
forms-feed = Avance
forms-chip-load = Avance por diente
forms-chip-load-no-flutes = filos sin fijar
forms-chip-load-no-rpm = velocidad del husillo sin fijar
forms-chip-load-missing-hover = Fíjalos en las propiedades de la herramienta: Herramientas en el navegador, luego la herramienta.
forms-flutes = Filos
forms-flutes-hover = Los filos de la herramienta, para el avance por diente. Sin marcar: desconocido.
forms-plunge-feed = Avance de penetración

# Rest machining: clear only what a larger tool left.
forms-rest-after = Restos tras
forms-rest-after-hover = Quitar solo lo que deja una herramienta mayor en estas formas: las esquinas que deja redondeadas y las ranuras en las que no cabe. Corta primero la cajera con esa herramienta
forms-rest-none = ninguna
forms-rest-endmill = fresa de { $diameter }

# Square inside corners.
forms-corners = Esquinas
forms-corners-hover = Esquinas interiores que una herramienta redonda deja redondeadas: un dogbone entra en la esquina por su bisectriz, un T-bone a lo largo de la pared más larga (la muesca queda en la más corta), para que una pieza cuadrada encaje hasta el fondo
forms-corners-round = redondeadas
forms-corners-dogbones = dogbones
forms-corners-tbones = T-bones
forms-corners-disabled = Un contorneado sobre la línea no tiene esquinas interiores
forms-corners-up-to = hasta
forms-corners-up-to-hover = Solo las esquinas así de agudas o más (las esquinas de 90° dibujadas con una ligera desviación también cuentan)
forms-corners-chosen = { $count ->
    [one] { $count } esquina elegida aparte
   *[other] { $count } esquinas elegidas una a una
}
forms-corners-chosen-hover = Esquinas pulsadas en el lienzo y elegidas aparte, diga lo que diga la fila de arriba
forms-corners-reset = Restablecer
forms-corners-reset-hover = Cada esquina vuelve a tener lo que dice la fila de arriba

# Holes: drilled, or bored with an endmill round a helix.
forms-holes-drilled-pecks = taladrados, picoteo { $peck }
forms-holes-drilled-once = taladrados de una vez
forms-holes-bore = taladrado helicoidal, { $step } por vuelta, { $direction }
forms-holes-cut-summary = { $start }–{ $end } { $unit }, { $method }
forms-holes-drill-end-depth-hover = Dónde termina la punta de la broca, medido hacia abajo desde la cara superior del material: el diámetro completo se detiene unas 0.3 × el diámetro de la broca más arriba
forms-pecks = Picoteo
forms-pecks-hover = Taladrar esta profundidad cada vez, saliendo del agujero entre medias para evacuar la viruta
forms-in-pecks = con picoteo
forms-peck = picoteo
forms-step-per-turn = Bajada por vuelta
forms-step-per-turn-hover = Lo máximo que baja la hélice en una vuelta
forms-bore-ramp-angle-hover = La hélice nunca tiene más pendiente que esto
forms-drill-feeds-summary = { $feed } { $unit } bajando
forms-drill-feed = Avance de taladrado

# How a profile holds its part.
forms-holding-none = ninguna
forms-holding-tabs = puentes
forms-holding-skin = piel de cebolla
forms-holding-skin-tabs = piel de cebolla y puentes
forms-holding-summary-tabs = { $holding }: { $count } × { $width } { $unit }, { $height } { $unit } de alto
forms-holding-summary-skin = { $summary }, piel { $thickness }
forms-section-holding = Sujeción
forms-hold-the-part = Sujetar la pieza
forms-hold-the-part-hover =
    Cómo se mantiene en su sitio una pieza recortada.
    Puentes: material que se deja en el fondo del corte; la pieza queda unida hasta que la liberas.
    Piel de cebolla: una capa fina que se deja todo alrededor durante el desbaste, y luego una última vuelta, tras todos los anillos de la operación, la atraviesa. La pieza queda suelta durante esa vuelta: añade puentes si las piezas no deben moverse entonces.
forms-tab-count = n.º de puentes
# Where a profile's tabs go (docs/specs/tabs-along-grain.md): X and Y name the edges.
forms-tab-placement = colocación
forms-tab-placement-hover = Dónde recibe cada contorno sus puentes, salvo que los hayas colocado a mano
forms-tab-around = alrededor
forms-tab-around-hover = Repartidos por igual alrededor del contorno, apartados de las esquinas
forms-tab-along-x = a lo largo de X
forms-tab-along-x-hover = En los bordes inferior y superior del contorno, que van en X, la mitad en cada uno. Con la veta a lo largo de ellos los puentes se sueltan con facilidad; de través sujetan más
forms-tab-along-y = a lo largo de Y
forms-tab-along-y-hover = En los bordes izquierdo y derecho del contorno, que van en Y, la mitad en cada uno. Con la veta a lo largo de ellos los puentes se sueltan con facilidad; de través sujetan más
forms-tab-width = ancho
forms-tab-height = alto
forms-tabs-placed = { $count ->
    [one] { $count } puente colocado a mano
   *[other] { $count } puentes colocados a mano
}
forms-tabs-placed-hover = Puentes arrastrados, añadidos o quitados en el lienzo; los contornos sin ninguno reciben el número de arriba, repartidos por igual
forms-tabs-reset = Restablecer
forms-tabs-reset-hover = Los puentes de cada contorno vuelven a colocarse según la colocación
forms-skin-thickness = espesor de piel
forms-skin-thickness-hover = Se deja por encima de la profundidad final hasta la última vuelta: como máximo una profundidad de pasada, y más fina que los puentes

# A profile's finishing pass.
forms-finish-none = ninguna
forms-finish-summary = { $stock } de sobrematerial, luego una vuelta
forms-finishing-pass = Pasada de acabado
forms-finishing-pass-hover = Desbastar dejando esto en la pared, y quitarlo después en una vuelta ligera a profundidad completa: una pared más limpia, sin marcas de pasadas. La vuelta baja en la ranura del desbaste, nunca sobre la pared acabada.
forms-finishing-lap = vuelta de acabado
forms-finishing-disabled = Un contorneado sobre la línea no tiene pared que acabar
# The material left on the wall for the finishing lap.
forms-finish-stock = sobrematerial
forms-pocket-finish-summary = paredes { $wall }, fondo { $floor }
forms-pocket-finish-hover = Desbasta dejando un poco en las paredes y el fondo, y luego quítalo: una pasada a nivel por el fondo y una vuelta a cada pared a toda la profundidad. Paredes más limpias sin escalones y una medida exacta para un ajuste.
forms-pocket-finish-tick = desbastar y luego acabar
forms-pocket-finish-rest = Un vaciado de restos ya es un repaso ligero
forms-pocket-finish-wall = Sobremedida de paredes
forms-pocket-finish-wall-hover = Se deja en cada pared, también en las islas, para la vuelta a toda la profundidad
forms-pocket-finish-floor = Sobremedida del fondo
forms-pocket-finish-floor-hover = Se deja sobre la profundidad final, para una pasada a nivel por el fondo; como mucho la profundidad de pasada. Un vaciado pasante no tiene fondo: 0

# A pocket's lead-in and lead-out.
forms-lead = Aproximación
forms-lead-hover = Entrar a la pared en arco desde la cajera ya vaciada y salir de ella igual, para que la herramienta nunca se detenga contra la pared. Una aproximación sin espacio se reduce o se omite (el informe lo indica).
forms-lead-in-out = aproximación y salida
forms-lead-radius = radio

# The G-code's X0 Y0.
forms-work-zero = Cero pieza X Y
forms-work-zero-hover = El punto que pasa a ser X0 Y0 en el código G. La geometría no se mueve.
forms-zero-drawing-origin = origen del dibujo
forms-zero-stock-centre = centro del material
forms-zero-stock-bottom-left = material, abajo a la izquierda
forms-zero-stock-bottom-right = material, abajo a la derecha
forms-zero-stock-top-left = material, arriba a la izquierda
forms-zero-stock-top-right = material, arriba a la derecha
forms-zero-point = punto
forms-zero-on-stock = En el material
forms-zero-on-stock-hover = Haga clic en una esquina o en el centro: el cero se queda ahí cuando cambia el tamaño del material
forms-zero-drawing-origin-button = Origen del dibujo
forms-zero-drawing-origin-hover = X0 Y0 donde el dibujo tiene su propio 0,0
forms-zero-at = Posición
forms-zero-at-hover = Dónde está el cero, en coordenadas del dibujo. Escribir un valor lo convierte en un punto propio.
forms-zero-note = El X0 Y0 Z0 del código G. Moverlo no mueve ningún corte, solo los números del programa. En la vista, selecciónelo y arrástrelo: se ajusta a las esquinas y al centro del material y al origen del dibujo.

# An imported DXF.
forms-file = Archivo
forms-units = Unidades
forms-dxf-inch = pulgadas (convertidas a mm)
forms-shapes = Formas
forms-section-placement = Posición, rotación y escala
forms-update-dxf = Actualizar desde un DXF o SVG…
forms-update-dxf-hover = Una nueva versión del dibujo: las operaciones conservan sus capas
# A button (verb).
forms-remove = Quitar
forms-remove-dxf-hover = Quitar este archivo de dibujo y sus formas

# A picture traced into shapes.
forms-picture = Imagen
forms-picture-pixels = { $width } × { $height } píxeles
forms-traced-as = Vectorizada como
forms-traced-outlines = contornos
forms-traced-centre-lines = líneas centrales
forms-traced-none = ninguno, un fondo sobre el que dibujar
forms-position = Posición
forms-picture-reset-position = La esquina del recuadro en X0 Y0
forms-rotation = Rotación
forms-instance-number = Instancia { $number }
forms-instance-cut-hover = Una instancia que no se corta se queda en el proyecto, dibujada a trazos.
forms-instance-cut-check = esta instancia
forms-instance-mirror-hover = Reflejada respecto al centro del recuadro de la pieza, antes de girarla. La concordancia sigue en concordancia.
forms-instance-angle-hover = Girada respecto al centro del recuadro de la pieza, grados en sentido antihorario. En la vista su asa redonda la gira; los cuartos de vuelta se ajustan a menos de 3°, Alt gira libremente.
forms-instance-move-x = movida X
forms-instance-move-y = movida Y
forms-instance-move-hover = A qué distancia queda de la pieza tal como está dibujada, tras reflejarla y girarla. Arrastre su sombra en la vista para moverla.
forms-instance-note = Enlazada con su pieza: las formas y operaciones de la pieza también se cortan aquí.
forms-picture-rotation-hover = Grados en sentido antihorario, cualquier ángulo, alrededor del centro de la imagen. La imagen se vectoriza tal cual y luego se giran sus formas.
forms-turn-ccw-hover = 90° en sentido antihorario
forms-turn-cw-hover = 90° en sentido horario
forms-picture-reset-rotation = Como está la imagen (0°)
forms-width = Ancho
forms-picture-width-hover = El ancho de la imagen antes de girarla; el alto se ajusta solo
forms-picture-height = alto { $height }
forms-layer = Capa
forms-picture-layer-hover = La capa en la que están sus formas, para las operaciones que la seleccionan
forms-trace-settings = Ajustes de vectorizado…
forms-trace-settings-hover = Umbral, suavizado, contornos o líneas centrales, con vista previa
forms-remove-picture-hover = Quitar la imagen y sus formas

# A text written in a built-in font.
forms-text = Texto
forms-text-hover = Lo que dice; Enter empieza una línea nueva
forms-font = Fuente
forms-text-font-missing = La fuente «{ $font }» no está en este ordenador. El texto conserva sus letras y se corta tal cual; para cambiar sus palabras o su tamaño, elige otra fuente. Moverlo y girarlo sigue funcionando.
forms-fonts-looking = Buscando fuentes…
forms-font-recent = Usadas recientemente
forms-font-builtin = Integradas
forms-font-computer = En este ordenador
forms-font-computer-none = No se encontraron otras fuentes. Instala una o ponla en la carpeta fonts de tu carpeta de ajustes.
forms-font-search = Buscar
forms-font-hover = Una fuente incluida: normal, manuscrita o decorativa (Guía del usuario: Texto)
forms-height = Altura
forms-text-height-hover = La altura de una letra mayúscula
forms-anchor = Anclaje
forms-anchor-hover = Qué es la Posición: la esquina inferior izquierda del recuadro del texto, o su centro. Un texto centrado sigue centrado cuando cambian sus palabras, la fuente o el tamaño
forms-anchor-corner = esquina inferior izquierda
forms-anchor-centre = centro
forms-text-reset-position = En X0 Y0
forms-text-arc = Sobre un arco
forms-text-arc-hover = Escribir el texto a lo largo de un círculo alrededor de su posición, como en una placa redonda
forms-text-arc-radius = Radio
forms-text-arc-radius-hover = El radio del círculo que pasa por el centro de las letras (media altura de mayúscula sobre la línea base); un texto arriba y otro abajo con el mismo radio comparten un anillo
forms-text-arc-side = Lado
forms-text-arc-side-hover = Arriba: las letras se apoyan por fuera y se leen en sentido horario. Abajo: derechas en la parte baja, leídas en sentido antihorario
forms-text-arc-top = Arriba
forms-text-arc-bottom = Abajo
forms-text-arc-angle = Ángulo
forms-text-arc-angle-hover = Cuánto gira el texto en su círculo desde la vertical arriba (arriba) o abajo (abajo), en sentido antihorario; se coloca ahí por su centro, inicio o final según la alineación
forms-text-arc-angle-reset = Volver a la vertical arriba o abajo
forms-text-arc-centre-hover = El centro del círculo del texto sobre el material, en { $unit }
forms-text-line = Línea
forms-text-line-hover = A lo largo de qué se escribe el texto: una línea recta, un círculo alrededor de su posición o una forma dibujada
forms-text-straight = Recta
forms-text-along = A lo largo de una forma
forms-text-along-hover = Escribir el texto a lo largo de una forma dibujada (elipse, spline, polilínea…); sus letras la siguen cuando la forma cambia
forms-text-along-none = Dibuje primero una forma a lo largo de la cual escribir
forms-text-along-shape = Forma
forms-text-along-shape-hover = La forma dibujada que siguen los centros de las letras; marque Construcción para que no se corte
forms-text-along-reversed = Invertido
forms-text-along-reversed-hover = Leer en sentido contrario al de la forma. Las letras quedan derechas a la izquierda del lector en ambos casos: en una elipse o un círculo dibujados, invertido va por arriba
forms-text-along-offset = Desplazamiento
forms-text-along-offset-hover = A qué distancia de la forma pasa la línea, a la izquierda de las letras (por fuera, arriba de un óvalo); negativo: a su derecha
forms-text-along-position-hover = El texto se sitúa en el punto de la forma más cercano a este, en { $unit }: por su centro, su inicio o su final según la alineación
forms-text-rotation-hover = Grados en sentido antihorario, cualquier ángulo, alrededor del centro del texto
forms-text-reset-rotation = Horizontal (0°)
forms-align = Alinear
forms-align-hover = Cómo se alinean las líneas entre sí
forms-align-left = izquierda
forms-align-centre = centro
forms-align-right = derecha
forms-letter-spacing = Espaciado de letras
forms-letter-spacing-hover = Espacio extra entre letras; 0: el propio de la fuente
forms-line-spacing = Interlineado
forms-line-spacing-hover = De la base de una línea a la siguiente, en alturas de mayúscula
# After the number: "1.2 × height".
forms-line-spacing-suffix = × altura
forms-text-layer-hover = La capa en la que están sus letras, para las operaciones que la seleccionan
forms-size = Tamaño
forms-remove-text-hover = Quitar el texto y sus letras

# The job settings. "Stock": the material the parts are cut from.
forms-job-settings = Máquina
forms-section-stock = Material en bruto
forms-stock-size = Tamaño
forms-thickness = Espesor
forms-material = Material
forms-material-hover = Tus propios avances por herramienta, de Biblioteca > Materiales. Elegirlo da a cada operación, y a las que añadas después, este material y sus valores. El material en bruto queda como está
forms-material-none = Ninguno
forms-material-not-in-library = { $name } (no está en tu biblioteca)
forms-material-from = De { $name }
forms-material-from-hover = Los avances, la profundidad de pasada y el paso lateral son los valores del material para esta herramienta
forms-material-changed = Cambiado respecto a { $name }
forms-material-use = Valores de { $name }
forms-material-use-hover = Cortar con los valores del material para esta herramienta
forms-material-save = Guardar en { $name }
forms-material-save-hover = Guardar estos avances, profundidad de pasada y paso lateral como valores del material para esta herramienta, para los próximos trabajos
forms-material-not-in = { $name } no tiene valores para esta herramienta
forms-material-no-values = { $name } (sin valores para esta herramienta)
forms-op-material-hover = Tus propios avances por herramienta, de Biblioteca > Materiales: la operación toma los valores de este material para su herramienta, y los sigue cuando cambias la herramienta
forms-max-overcut = Prof. máx. bajo el material
forms-max-overcut-hover = Cuánto puede bajar un corte por debajo del material (en el tablero de sacrificio). Los cortes dentro de ese margen generan una advertencia; los más profundos se rechazan.
forms-stock-position = Posición del material
forms-stock-corner-at-origin = esquina en el origen del dibujo
forms-stock-corner-at-origin-hover = La esquina inferior izquierda del material en el 0,0 del dibujo: dibuja con las coordenadas del material, todas positivas
forms-stock-centred-on-origin = centrado en el origen del dibujo
forms-stock-centred-on-drawing = centrado en el dibujo
forms-stock-margin = margen
forms-stock-fits-hover = El contorno del dibujo más el margen a cada lado, centrado en el dibujo; sigue al dibujo
forms-stock-fit = Contorno + margen
forms-stock-fit-hover = Centrar el material en el contorno del dibujo y darle el tamaño del contorno más un margen, siguiéndolo
forms-stock-fixed-size = Tamaño fijo
forms-stock-fixed-size-hover = Un tamaño que escribes, para un tablero que quieres usar: centrado en el contorno del dibujo, o con su esquina en el origen del dibujo (abajo)
forms-drawing-size-note = Dibujo { $size }
forms-zero-summary = X0 Y0 { $xy } · Z0 { $z }
forms-material-each-op = Cada operación puede elegir el suyo, bajo su herramienta.
forms-drawing-size-hover = El tamaño del contorno del dibujo (lo que se corta; sin la geometría auxiliar). El contorno del corte, con la herramienta, aparece en el informe tras Calcular
forms-z-zero = Cero Z
forms-z-zero-top = cara superior del material
forms-z-zero-bottom = cara inferior del material
forms-machine-summary = { $post }, Z segura { $safe_z }, { $spindle }
forms-section-machine = Máquina
forms-from-profile = Del perfil
forms-edit-here = Editar aquí
forms-edit-here-hover = Cambiar los valores de la máquina solo para este proyecto; sigue vinculada y muestra lo que difiere
forms-safe-z-job = Z segura (este trabajo)
forms-safe-z-hover = La altura para los movimientos rápidos laterales, por encima del material y de sus bridas

# The project's tools.
forms-tools = Herramientas
forms-add-from-library = Añadir de la biblioteca…
forms-new-tool = Herramienta nueva
forms-tool-not-used = sin usar
# $operations: a list of operation numbers, "1, 3".
forms-tool-used-by = operaciones { $operations }
forms-tool-not-used-long = No la usa ninguna operación
forms-tool-cuts = Corta las operaciones { $operations }
forms-tool-number = Número
forms-tool-number-hover = El número de la herramienta: su T en el código G. Las operaciones que la usan lo siguen.
forms-tool-number-taken = T{ $number } es de otra herramienta
forms-remove-tool = Quitar herramienta
forms-remove-tool-disabled = La usan las operaciones { $operations }; primero asígnales otra herramienta
# An icon button that puts a value back.
forms-reset = Restablecer

# A DXF's position, rotation and scale.
forms-dxf-reset-position = Volver a donde lo tiene el archivo (giro y escala se mantienen)
forms-bottom-left = Abajo izquierda
forms-bottom-left-hover = La esquina del dibujo a { $margin } de la esquina inferior izquierda del material
# A button: centre the drawing on the stock.
forms-centre = Centrar
forms-centre-hover = El centro del dibujo sobre el centro del material
forms-dxf-rotation-hover = Grados en sentido antihorario desde el archivo tal como se dibujó, cualquier ángulo, alrededor del centro del dibujo
forms-dxf-reset-rotation = Volver al ángulo propio del archivo (0°)
forms-scale = Escala
forms-scale-hover = Desde el archivo tal como se dibujó, alrededor del centro del dibujo. Los tamaños de herramienta, las profundidades y los puentes no se escalan.
forms-dxf-reset-scale = Volver al tamaño propio del archivo (× 1)

# A part: a group of operations cut one after the other.
forms-part-number = Pieza { $number }
# Label of the on/off checkbox (verb): whether the part is cut.
forms-part-cut = Cortar
forms-part-cut-hover = Desactivado: la pieza y sus operaciones siguen en el proyecto, sin cortarse
forms-part-cut-check = esta pieza y sus operaciones
forms-part-mirror = Reflejar
forms-instance-setup = Sujeción
forms-part-boards = Dónde se corta
forms-part-boards-none = Sin colocar
forms-part-boards-count = { $count } sujeciones
forms-part-stock = Material en bruto
forms-part-stock-hover = De qué se corta la pieza. Nada se mueve: en un tablero de otro material, la pieza recibe una nota y un botón que la mueve
forms-part-stock-any = Cualquier material en bruto
forms-part-stock-any-material = Cualquiera
forms-part-stock-thickness-hover = Marcado: la pieza se corta de un material en bruto de este grosor
forms-part-stock-elsewhere = El tablero de esta pieza no es de su material
forms-part-stock-move-to = Mover a { $setup } ({ $stock })
forms-part-stock-move-new = Mover a una sujeción nueva de { $stock }
forms-part-stock-move-hover = Se mueven todas las instancias de la pieza; sus cortes pasantes siguen ese tablero
forms-part-mirror-hover = Cortar la pieza reflejada respecto a la línea central de sus formas; el dibujo queda como está. Dentro sigue dentro, en concordancia sigue en concordancia
forms-part-mirror-none = Sin reflejar
forms-active = Activa
forms-active-hover = Las operaciones nuevas van a la pieza activa. Haz clic derecho en una pieza para activarla
forms-active-yes = sí: aquí van las operaciones nuevas
forms-activate = Activar
forms-operations = Operaciones
forms-operations-none = ninguna todavía
forms-copies-one = una
forms-copies = Instancias
forms-parts-note = Las piezas se cortan una tras otra, cada una con sus instancias.
forms-setup = Sujeción
forms-setup-cut = Cortarla
forms-setup-cut-hover = Desactivada: se conserva, pero no se corta ninguna de sus piezas
forms-setup-cut-check = esta sujeción y sus piezas
forms-setup-parts = Piezas
forms-setup-board = Tablero
forms-setup-board-hover = El reverso de otra sujeción es el mismo tablero dado la vuelta: comparte su material y su cero pieza, y sus cortes se reflejan
forms-setup-board-own = Su propio tablero
forms-setup-board-back = Reverso de { $setup }
forms-setup-turn = Dar la vuelta
forms-setup-turn-hover = Cómo se da la vuelta al tablero: sobre su eje vertical (de izquierda a derecha) u horizontal (de abajo arriba)
forms-setup-turn-left-right = De izquierda a derecha
forms-setup-turn-top-bottom = De abajo arriba
forms-setup-register = Recolocar con
forms-setup-register-hover = Pasadores en agujeros sobre el eje de giro vuelven a colocar el tablero con exactitud; una esquina de tope exige un tamaño de tablero exacto
forms-setup-register-pins = Pasadores
forms-setup-register-corner = Una esquina de tope
forms-setup-dowels = Agujeros de pasador
forms-setup-dowels-there = Operación { $number }
forms-setup-add-dowels = Añadir agujeros de pasador
forms-setup-add-dowels-hover = Dos agujeros sobre el eje de giro, en el margen, cortados primero con { $front }: a través del tablero y 8 mm en el tablero de sacrificio, para pasadores de 8 mm
forms-setup-back-side = Reverso
forms-setup-back-side-hover = La sujeción que es este tablero dado la vuelta, para cortar la otra cara
forms-setup-back-none = Ninguno
forms-setup-add-back = Añadir el reverso
forms-setup-add-back-hover = Una nueva sujeción: este tablero dado la vuelta, con una pieza propia. Dibuja el reverso visto desde el anverso, a través del tablero: sus cortes se reflejan
forms-setup-dowels-open-hover = Abrir la operación que corta los agujeros de pasador
forms-setup-remove-dowels-hover = Quitar los agujeros de pasador: su operación y sus dos círculos
forms-setup-place-dowels = Recolocar
forms-setup-place-dowels-hover = Mover los agujeros de pasador a donde van ahora, lejos de los cortes de ambas caras; un cero en el primer pasador se mueve con él. Solo antes de mecanizar el anverso: después sus agujeros ya están hechos
forms-setup-dowels-none = Aún ninguno
forms-setup-dowels-none-hover = El reverso se recoloca con pasadores, y { $front } aún no tiene agujeros para ellos
forms-shared-with-front = { $back } es el tablero de { $front } dado la vuelta: comparte su material y su cero pieza. Cámbialos allí.
forms-open-front = Abrir { $front }
forms-thinner-after-surfacing = Su tablero tiene { $thickness } de grosor tras el planeado de { $front }.
forms-setup-make-active = Hacerla la sujeción activa, para cambiar su tablero y su cero
forms-remove-setup = Quitar sujeción
forms-copies-hover = La pieza colocada otra vez: cada instancia corta las mismas formas y operaciones, movida, girada o reflejada. Añada una desde el menú contextual de la pieza, o cree una cuadrícula abajo. Haga clic en una instancia en la vista para moverla o girarla.
forms-instances-none = Quitar todas
forms-instances-grid = Crear la cuadrícula
forms-grid-columns = columnas
forms-grid-rows = filas
# Instance to instance distance, in X and in Y.
forms-pitch-x = paso X
forms-pitch-y = paso Y
forms-gap = separación
forms-gap-hover = Crea la cuadrícula con el paso que deja esta distancia entre los cortes de las vecinas.
forms-order = orden

# The machine. "Post": the post-processor that writes the G-code.
forms-post = Postprocesador
forms-post-yours = { $name } (tuyo)
forms-post-folder-hover = Tus propios postprocesadores van en { $folder }
forms-post-builtin-hover = Los postprocesadores incluidos
forms-gcode-units = Unidades del código G
forms-gcode-units-hover = Las unidades en que se escribe el código G: mm (G21) o pulgadas (G20), según esté configurado tu controlador. Todo lo demás del proyecto sigue en mm
forms-gcode-mm = mm (G21)
forms-gcode-inch = pulgadas (G20)
forms-spindle = Husillo
forms-spindle-cw = horario (M3)
forms-spindle-ccw = antihorario (M4)
forms-max-feed = Avance máx.
forms-tool-changes = Cambios de herramienta
forms-tool-changes-hover = Con varias herramientas: un archivo de código G por herramienta (entre archivos cambia la herramienta y fija el cero Z), o un solo archivo con cambios de herramienta M6 que gestiona tu programa de envío (GRBL por sí solo rechaza M6)
forms-tool-change-files = un archivo por herramienta
forms-tool-change-program = un archivo con M6 (tu programa de envío gestiona el cambio)
forms-travel = Recorrido X Y Z
forms-max-feed-not-set = sin definir
forms-path-blend = Suavizado de trayectoria
forms-path-blend-hover = Cuánto puede redondear LinuxCNC las esquinas para seguir en movimiento (G64 P): 0 se detiene en cada esquina; como máximo 0,05 mm. Sin marcar, el valor del postprocesador.
forms-path-blend-default = { $value } (valor del postprocesador)
forms-travel-not-checked = sin comprobar
forms-revert-hover = "{ $name }" tiene { $value }: haz clic para tomarlo
forms-post-yours-copied = Tuyo, copiado al proyecto
forms-post-changed = Tu archivo de postprocesador ha cambiado
forms-post-update = Actualizar
forms-post-update-hover = Copiar el postprocesador tal como está ahora al proyecto
forms-post-file-missing = Tuyo; el proyecto conserva su copia (el archivo no está)

# A tool's values.
forms-tool-type = Tipo
forms-diameter = Diámetro
forms-diameter-hover = El diámetro de corte, no el del mango: en una fresa en V, la parte más ancha de su filo
forms-spindle-speed = Vel. del husillo
forms-centre-cutting = Corte al centro
forms-yes = sí
forms-no = no
forms-unknown = desconocido
forms-angle = Ángulo
forms-angle-hover = El ángulo incluido de la V; el tallado en V lo necesita
forms-tip = Punta
forms-tip-hover = El diámetro de la punta plana; sin definir se toma como puntiaguda
forms-pointed = puntiaguda
forms-corner-radius = Radio de esquina
forms-corner-radius-hover = El radio de las esquinas redondeadas (fresa tórica): los relieves se cortan con su forma real, los cajeados conservan un redondeo al pie de las paredes. Sin definir: esquinas vivas
forms-square = vivas

# A rest pass of a pocket: a smaller tool clears what the one before left.
forms-rest-pass-of = operación { $number }
forms-rest-pass-of-named = operación { $number } ({ $name })
forms-rest-pass-facts = { $start }–{ $end } { $unit }, holgura { $clearance } { $unit }, { $direction }
forms-rest-pass = Pasada de restos
forms-rest-of = Restos de
forms-rest-of-hover = Corta las formas y profundidades de su cajera, y solo quita lo que deja la herramienta anterior
# A button: show the pocket.
forms-open = Abrir
forms-from-pocket = De la cajera
forms-after-tool = Tras herramienta
forms-after-tool-hover = Quita lo que deja esta herramienta: la de la cajera, o la de la pasada anterior
forms-cut-it = Cortarla
forms-cut-it-hover = Desactivado: se conserva, pero no se corta
forms-rest-pass-note = Se corta después de las cajeras contiguas a su cajera que usan la misma herramienta, todas sus pasadas de restos juntas: la herramienta pequeña entra una sola vez.
forms-remove-rest-pass = Quitar pasada de restos
forms-floor-pass = Pasada de fondo
forms-floor-of = Fondo de
forms-floor-of-hover = Corta las formas de su tallado en V hasta su profundidad final, apartada de las paredes inclinadas
forms-from-vcarve = Del tallado en V
forms-floor-pass-facts = { $start }–{ $end } { $unit }, { $inset } { $unit } hacia dentro del contorno
forms-floor-pass-note = Se corta antes de los tallados en V contiguos que usan la misma fresa en V, todas sus pasadas de fondo juntas. Donde la fresa plana no llega, la fresa en V repasa a lo largo de la línea central.
forms-remove-floor-pass = Quitar pasada de fondo
forms-floor-hint = Deja parte del fondo: una de { $largest } como máximo lo vaciaría entero.
forms-floor-hint-library = En tu biblioteca: { $tools }

# Font styles, headings in the font list.
forms-font-plain = Normal
forms-font-script = Manuscrita
forms-font-display = Decorativa
forms-font-single-line = Un solo trazo
forms-font-arabic = Árabe
forms-explode-dxf = Descomponer…
forms-explode-dxf-hover = Convertir las formas de este DXF en formas dibujadas que puedes editar; se pierde el vínculo con el archivo DXF

## The Statistics section of an operation (docs/specs/operation-statistics.md)
forms-section-statistics = Estadísticas
forms-statistics-time = Tiempo
forms-statistics-length-time = { $length }, { $time }
forms-statistics-cutting = Corte
forms-statistics-cutting-hover = Movimientos de avance hacia un lado: rectas, arcos, rampas y hélices, medidos en 3D
forms-statistics-plunging = Penetración
forms-statistics-plunging-hover = Movimientos de avance rectos hacia abajo o arriba: penetraciones y taladrado
forms-statistics-rapids = Rápidos
forms-statistics-rapids-hover = Movimientos rápidos (G0), incluidos hacia arriba y abajo
forms-statistics-lifts = Subidas
forms-statistics-lifts-hover = Cuántas veces sube la herramienta en rápido: entre trayectorias y en cada picoteo de un taladrado por picoteo
forms-statistics-copies = Para { $copies } instancias, la pieza incluida.
forms-statistics-generate = Genere (F5) para ver las estadísticas.
forms-statistics-generating = Generando…
forms-statistics-failed = No generado: vea el informe.
forms-statistics-off = Desactivada: no se corta.
forms-statistics-out-of-date = desactualizado
forms-statistics-not-generated = no generado
forms-statistics-off-summary = desactivada
forms-statistics-operations-hover = Las operaciones y sus pasadas de restos y de fondo contadas aquí: las que se cortan
forms-statistics-empty = Sin operaciones.
forms-statistics-empty-summary = sin operaciones
forms-slot-feed = Avance ranura
forms-slot-feed-hover = El avance de los anillos a todo el ancho: el primer anillo de cada profundidad y el primero de cada rama. Vacío: el avance
forms-slot-step-down = Prof. de pasada ranura
forms-slot-step-down-hover = Los anillos a todo el ancho bajan a cada profundidad en pasos no más profundos que esto, antes de que los otros anillos corten toda la pasada de una vez
forms-pocket-step-down-hover = Lo más profundo que baja cada pasada; los anillos con paso lateral la cortan de una vez
forms-material-speed-differs = Los valores de { $name } son para { $rpm } rpm; la herramienta gira a { $runs }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
forms-relief-depth = Profundidad
forms-relief-depth-hover = Cuánto baja el relieve: la profundidad de su modelo. Cambiarla aquí cambia el modelo y cada relieve que sale de él
forms-relief-stepover-hover = La distancia entre líneas, como parte del diámetro de la herramienta: menor es más liso y más lento
forms-relief-ridge = Crestas
forms-relief-ridge-hover = La altura de las crestas que deja la fresa de punta esférica entre sus líneas en terreno plano. Por debajo de 0,02 mm la madera no las muestra; un paso más fino solo tarda más
forms-relief-deep = { $depth } de profundidad solo con esta herramienta: añade una pasada de desbaste (clic derecho en el relieve) para que la fresa esférica no lo quite todo
forms-section-rim = Borde
forms-rim-none = ninguno
forms-rim-summary = { $width } alrededor: { $shape }, rampa a { $angle }°
forms-rim-hover = Una zona plana en el fondo del relieve alrededor y luego una rampa hasta la superficie del tablero: el modelo no queda en una zanja y cada línea empieza en la superficie
forms-rim-shape = Alrededor de
forms-rim-outline = el contorno
forms-rim-box = un rectángulo
forms-rim-width = Ancho de la zona plana
forms-rim-width-hover = Hasta dónde llega la zona plana del fondo desde el contorno o desde el rectángulo del modelo
forms-rim-corner = Radio de las esquinas
forms-rim-ramp = Rampa
forms-rim-ramp-hover = La pendiente desde la zona plana hasta la superficie del tablero, desde la horizontal: a 45° se extiende tanto como profundo es el relieve; 90° es una pared recta
forms-relief-angle-hover = La dirección de las líneas desde X. Líneas en ángulo con los bordes largos del modelo dejan menos marcas
forms-relief-zigzag-hover = Ida y vuelta por las líneas, o cada línea en el mismo sentido, subiendo entre ellas
forms-roughing-pass = Pasada de desbaste
forms-roughing-of = Desbaste de
forms-roughing-of-hover = El relieve que esta pasada desbasta antes del acabado
forms-from-relief = Del relieve
forms-roughing-facts = { $start }–{ $end } { $unit }, líneas a { $angle }°
forms-roughing-step-down-hover = La distancia entre niveles: el material se quita un nivel cada vez
forms-roughing-allowance = Sobrematerial
forms-roughing-allowance-hover = Lo que queda sobre el modelo para el acabado, alrededor: también en los lados empinados
forms-roughing-note = Se corta justo antes del relieve. Nunca corta más ancho de lo que alcanza el acabado, y el programa se comprueba para mantener el sobrematerial sobre el modelo.
forms-remove-roughing = Quitar pasada de desbaste
forms-smoothing-pass = Pasada de alisado
forms-smoothing-of = Alisado de
forms-smoothing-of-hover = El relieve que esta pasada alisa tras su desbaste
forms-smoothing-facts = { $start }–{ $end } { $unit }
forms-smoothing-angle = Líneas a
forms-smoothing-angle-hover = La dirección de las líneas desde X. Cruzando las líneas del desbaste, quita los escalones que dejan
forms-smoothing-allowance-hover = Lo que queda en el modelo para el acabado, por todos lados: normalmente el del desbaste
forms-smoothing-note = Se corta tras la pasada de desbaste y antes del relieve, siguiendo la superficie una vez. El programa se comprueba para mantener el sobrematerial sobre el modelo.
forms-remove-smoothing = Quitar la pasada de alisado
forms-add-smoothing = Añadir pasada de alisado
forms-add-smoothing-hover = La herramienta de desbaste sigue la superficie una vez más, con sus líneas cruzando estas, y quita los escalones que dejan en las pendientes
forms-rim-hull = Más lleno
forms-rim-hull-hover = Cuánto se rellena el contorno del borde: 0 % sigue el contorno del modelo con todas sus entrantes; más rellena primero las entrantes estrechas y luego las anchas; 100 % rodea el modelo como una goma elástica (su envolvente convexa). La rampa mantiene su ángulo.
forms-picture-white-high = El blanco es arriba
forms-picture-white-high-hover = Las partes blancas de la imagen son la cara superior del relieve y el negro el fondo; desmarque para un mapa de profundidad al revés
forms-picture-smoothing = Suavizado
forms-picture-smoothing-hover = Un desenfoque sobre las alturas, su radio en el tablero: quita el ruido de píxeles y el grano de una foto; 0 deja la imagen tal cual
forms-picture-background = Fondo
forms-picture-background-hover = Los grises más oscuros hasta esta proporción son fondo, no el modelo: el contorno rodea el resto, y el borde lo rodea a él. 0 % toma toda la imagen
forms-picture-gamma = Gamma
forms-picture-gamma-hover = Las alturas curvadas: por encima de 1 el fondo más plano y las cimas más empinadas, por debajo al revés; 1 como la imagen
forms-picture-kind = Tipo
forms-picture-kind-hover = Mapa de profundidad: el brillo de la imagen es la altura. Inflada: sus formas en blanco y negro, cada una subiendo desde su borde, para logotipos y letras
forms-picture-kind-depth = Mapa de profundidad
forms-picture-kind-inflate = Inflada
forms-picture-threshold = Umbral
forms-picture-threshold-hover = Los grises más oscuros que este son negros: las formas. Automático lo elige a partir de la imagen
forms-picture-automatic = Automático
forms-picture-invert = Invertir
forms-picture-invert-hover = El blanco es la forma, no el negro
forms-picture-profile = Perfil
forms-picture-profile-hover = Cómo sube una forma desde su borde: redondo, un cojín; recto, una arista a lo largo de cada trazo, como cincelada
forms-picture-profile-round = Redondo
forms-picture-profile-straight = Recto
forms-picture-reach = Alcance
forms-picture-reach-hover = Hasta dónde desde el borde sigue subiendo una forma: lo más ancho se aplana a toda la profundidad. Automático: la mitad del ancho de la forma más ancha, nada se aplana. Para letras, más o menos medio trazo
forms-kind-flute = Acanalado
forms-flute-cut-summary = { $depth } de profundidad, rampas { $start } / { $end }, { $shape }
forms-flute-start-hover = Dónde están los extremos del acanalado, desde la cara superior: 0 para arriba, más para un acanalado en el fondo de un vaciado
forms-flute-depth = Profundidad
forms-flute-depth-hover = La profundidad del acanalado en su centro, desde la cara superior
forms-flute-width-value = { $width } de ancho arriba
forms-flute-passes-hover = Desactivado: todo el acanalado en una pasada. Activado: pasadas iguales no más profundas que esto, cada una con las mismas rampas
forms-flute-ramp-start = Rampa inicial
forms-flute-ramp-start-hover = A qué distancia del primer extremo (tal como se dibujó) el acanalado llega a su profundidad. 0: un extremo recto
forms-flute-ramp-end = Rampa final
forms-flute-ramp-end-hover = A qué distancia del último extremo el acanalado empieza a subir. 0: un extremo recto
forms-flute-ramp = Rampa
forms-flute-ramp-hover = Recta: una pendiente uniforme. Curva: más empinada en la superficie, entra suave en el fondo, sin una línea visible al final de la rampa
forms-ramp-straight = rectas
forms-ramp-curved = curvas
forms-kind-pattern = Patrón
forms-section-pattern = Patrón
forms-pattern = Patrón
forms-pattern-summary = { $kind }, separadas { $spacing }
forms-pattern-lines = líneas
forms-pattern-cross = trama cruzada
forms-pattern-rings = anillos
forms-pattern-waves = ondas
forms-pattern-spacing = Separación
forms-pattern-spacing-hover = Del centro de una ranura al de la siguiente
forms-pattern-angle = Ángulo
forms-pattern-angle-hover = La dirección de las líneas desde el eje X, en sentido antihorario
forms-pattern-between = Ángulo entre
forms-pattern-between-hover = El ángulo entre los dos grupos de líneas: 90° da cuadrados, 60° rombos
forms-pattern-wavelength = Longitud de onda
forms-pattern-height = Altura
forms-pattern-height-hover = La altura de la onda, de arriba abajo
forms-pattern-inside = Dentro del borde
forms-pattern-inside-hover = Activado: las ranuras terminan a media anchura de ranura de la línea, fuera de los agujeros. Desactivado: llegan hasta la línea
forms-pattern-cut-summary = { $depth } de profundidad
forms-pattern-width-value = cada ranura { $width } de ancho arriba
forms-pattern-ends = Extremos
forms-pattern-ends-hover = 0: extremos rectos. Más: cada ranura entra y sale en rampa en esta longitud, en punta con una fresa en V
forms-kind-prism = Prisma
forms-prism-cut-summary = bordes a como mucho { $depth }, { $direction }
forms-prism-start-hover = Dónde está la superficie, desde la cara superior: 0 para arriba, más para un prisma en el fondo de un vaciado
forms-prism-max-depth = Profundidad máxima
forms-prism-max-depth-hover = Desactivado: los bordes bajan lo que las formas y el cono de la fresa necesitan, la arista en la superficie. Activado: no más hondo que esto, la parte de arriba plana: formas biseladas
forms-prism-flat-top = Arriba plano
forms-prism-deepest-value = bordes a como mucho { $depth } con la fresa de { $angle }°
forms-pattern-dashes = trazos
forms-pattern-herringbone = espiga
forms-pattern-scales = escamas
forms-pattern-sunburst = sol
forms-pattern-length = Longitud del trazo
forms-pattern-gap = Hueco
forms-pattern-radius = Radio
forms-pattern-pitch = Paso
forms-pattern-pitch-hover = La distancia entre trazos alrededor de cada anillo
forms-pattern-whole = Solo trazos enteros
forms-pattern-whole-hover = Activado: se omite un trazo que el borde o un agujero cortaría, y cada trazo conserva sus dos extremos afilados. Desactivado: los trazos se recortan en el borde
forms-kind-moulding = Moldura
forms-moulding-cove = mediacaña
forms-moulding-roundover = cuarto bocel
forms-moulding-ogee = gola
forms-moulding-bead = junquillo
forms-moulding-flute = estría
forms-moulding-shape = forma dibujada
forms-moulding-left = a la izquierda de la trayectoria
forms-moulding-right = a la derecha de la trayectoria
forms-moulding-summary = { $profile }, { $side }
forms-section-profile = Perfil
forms-moulding-profile = Perfil
forms-moulding-width = Anchura
forms-moulding-shape-id = Forma
forms-moulding-shape-hover = La forma abierta dibujada leída como sección: hacia la derecha a lo ancho, hacia arriba; dibújala como geometría de construcción
forms-moulding-side-hover = Dónde queda el perfil: fuera o dentro de una trayectoria cerrada, a la izquierda o derecha de una abierta tal como se dibujó
forms-moulding-square = rectos
forms-moulding-round = redondos
forms-moulding-taper = en rampa
forms-moulding-ends = Extremos
forms-moulding-ends-hover = Cómo termina la moldura en una trayectoria abierta: recta hasta el final, girada alrededor del punto final como una fresa detenida, o desvaneciéndose en la tabla
forms-moulding-taper-length = Longitud de la rampa
forms-moulding-cut-summary = paso { $stepover }, { $direction }
forms-moulding-stepover = Paso
forms-moulding-stepover-hover = La distancia entre pasadas a través del perfil: menor, más liso
forms-moulding-preview-hover = El perfil en sección, a escala: la tabla con el perfil cortado, la trayectoria en la marca
forms-section-pieces = Trozos
forms-pieces-on = Mecanizar en trozos
forms-pieces-on-hover = Una forma más grande que sus tableros, mecanizada como un puzle: las juntas la dividen en trozos que caben cada uno en un tablero, unidos con lengüetas o dedos. Cada trozo es un programa propio.
forms-pieces-off = un tablero
forms-pieces-board = Tableros
forms-pieces-board-hover = Los tableros que tiene: cada trozo, con sus uniones y el margen, cabe en uno.
forms-pieces-grid = Cuadrícula
forms-pieces-grid-auto = Los menos que quepan
forms-pieces-joint = Unión
forms-pieces-knobs = Lengüetas de puzle
forms-pieces-fingers = Dedos
forms-pieces-size = Tamaño de unión
forms-pieces-size-hover = La cabeza de una lengüeta de lado a lado, o el largo de un dedo. Su curva más cerrada debe servir a la herramienta de recorte: en lengüetas, el radio de la herramienta más la holgura es como mucho un quinto del tamaño.
forms-pieces-spacing = Separación
forms-pieces-spacing-hover = De lengüeta a lengüeta, o un dedo y un hueco, a lo largo de una junta: al menos dos tamaños de unión.
forms-pieces-clearance = Holgura
forms-pieces-clearance-hover = El espacio entre dos trozos en una junta, para la cola. Cada trozo da la mitad.
forms-pieces-shift-x = Junta { $seam } en X
forms-pieces-shift-y = Junta { $seam } en Y
forms-pieces-shift-hover = Mueva la junta de su sitio regular, para apartarla de una letra o de un sitio estrecho.
