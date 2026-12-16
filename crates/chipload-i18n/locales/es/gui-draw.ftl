# Drawing shapes with the mouse: the status bar while drawing, and snapping
# (crates/chipload-gui/src/draw.rs). Esc, Enter and Backspace are keyboard keys; the
# grid is the step clicks are rounded to, e.g. "1 mm".

draw-status-circle-start = Dibujando un círculo: haz clic en el centro (cuadrícula { $grid }, Esc cancela)
draw-status-circle = Dibujando un círculo de radio { $radius }: haz clic en un punto del círculo (cuadrícula { $grid }, Esc cancela)
draw-status-rectangle-start = Dibujando un rectángulo: haz clic en una esquina (cuadrícula { $grid }, Esc cancela)
draw-status-ellipse-start = Dibujando una elipse: haz clic en una esquina de su caja (cuadrícula { $grid }, Esc cancela)
# The rectangle's size so far: along X, then along Y.
draw-status-rectangle = Dibujando un rectángulo de { $length } x { $width }: haz clic en la esquina opuesta (cuadrícula { $grid }, Esc cancela)
draw-status-ellipse = Dibujando una elipse de { $length } x { $width }: haz clic en la esquina opuesta de su caja (cuadrícula { $grid }, Esc cancela)
draw-status-polyline-start = Dibujando una polilínea de { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }: haz clic en el primer punto (cuadrícula { $grid }, Esc cancela)
draw-status-polyline = Dibujando una polilínea de { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }: haz clic en el siguiente punto; Enter o doble clic la termina abierta, el primer punto la cierra, Backspace quita el último punto (cuadrícula { $grid }, Esc cancela)

# Why a click did nothing.
draw-no-size-circle = el círculo no tendría tamaño
draw-no-size-rectangle = el rectángulo no tendría tamaño
draw-no-size-ellipse = la elipse no tendría tamaño
draw-polyline-too-short = una polilínea necesita al menos 2 puntos
draw-arc-behind = ningún arco tangente llega a un punto justo detrás: haga clic a un lado, o cambie a líneas (L)

# The point the cursor snapped to, on contour #4.
draw-snap-end = extremo de #{ $contour }
draw-snap-centre = centro de #{ $contour }
draw-snap-middle = punto medio de #{ $contour }
draw-snap-intersection = intersección de #{ $contour } y #{ $other }
draw-snap-intersection-self = intersección en #{ $contour }
draw-snap-quadrant = cuadrante de #{ $contour }
draw-snap-perpendicular = perpendicular a #{ $contour }
draw-snap-tangent = tangente a #{ $contour }
draw-snap-nearest = sobre #{ $contour }

# A value typed while drawing that can't be used.
draw-entry-unreadable = no se puede leer: escriba x,y  @dx,dy  una longitud, o longitud<ángulo
draw-entry-needs-point = el primer punto: escriba x,y
draw-entry-no-direction = aleje el cursor del último punto para dar la dirección
draw-status-arc-start = Dibujando un arco: haga clic donde empieza (rejilla { $grid }, Esc cancela)
draw-status-arc-end = Dibujando un arco, cuerda { $length }: haga clic donde termina (rejilla { $grid }, Esc cancela)
draw-status-arc = Dibujando un arco de radio { $radius }: haga clic en un punto por el que pasa, o escriba su radio (rejilla { $grid }, Esc cancela)
draw-status-slot-start = Dibujando una ranura: haga clic en el centro de un extremo (rejilla { $grid }, Esc cancela)
draw-status-slot-end = Dibujando una ranura, { $length } entre los extremos: haga clic en el centro del otro extremo (rejilla { $grid }, Esc cancela)
draw-status-slot = Dibujando una ranura de ancho { $width }: haga clic para dar su ancho, o escríbalo (rejilla { $grid }, Esc cancela)
draw-arc-on-a-line = los tres puntos están en una línea: use la herramienta polilínea
draw-no-size-slot = la ranura no tendría longitud o ancho
draw-entry-radius-too-small = el radio debe ser al menos la mitad de la distancia entre los extremos
draw-entry-no-side = mueva el cursor hacia el lado al que debe curvarse el arco
draw-status-polygon-start = Dibujando un polígono: haga clic en el centro (rejilla { $grid }, Esc cancela)
draw-status-polygon = Dibujando un polígono de radio { $radius }: haga clic en un vértice (rejilla { $grid }, Esc cancela)
modify-offset-pick = Desfase: seleccione las formas (haga clic en una; Ctrl añade), Esc termina
modify-offset-status = Desfase { $distance } { $side }: haga clic, o escriba la distancia (Alt: fuera de la rejilla, Esc termina)
modify-offset-done = { $count ->
    [one] Se añadió un desfase
   *[other] Se añadieron { $count } desfases
} a { $distance }.
modify-side-outside = por fuera
modify-side-inside = por dentro
modify-side-left = a la izquierda
modify-side-right = a la derecha
modify-corners-round = Esquinas redondeadas
modify-corners-sharp = Esquinas vivas
modify-corners-hover = Redondeadas: el desfase exacto, arcos en las esquinas. Vivas: los lados prolongados hasta encontrarse, como un marco.
modify-offset-count = Cantidad
modify-fillet-status = Redondeo: haga clic en una esquina (Mayús+clic: todas las de su forma), o en una forma y luego en otra para redondear entre ellas; un radio negativo hace mediacañas; Esc termina
modify-chamfer-status = Chaflán: haga clic en una esquina (Mayús+clic: todas las de su forma), o en una línea y luego en otra para cortar entre ellas; Esc termina
modify-between-second = Ahora haga clic en la segunda forma, en la parte que se conserva; Esc olvida la primera
modify-fillet-radius = Radio
modify-fillet-radius-hover = 0 vuelve viva una esquina. Negativo: una mediacaña, la esquina recortada por un arco de ese tamaño centrado en ella (entre lados rectos)
modify-chamfer-distance = Distancia
modify-trim-status = Recortar: haga clic en el trozo de una forma dibujada que se quita; se muestra antes del clic (Esc termina)
modify-extend-status = Alargar: haga clic cerca del extremo de una forma abierta para alargarla hasta la forma siguiente (Esc termina)
modify-break-status = Partir: haga clic en una forma dibujada donde deba partirse (Esc termina)
modify-extend-closed = una forma cerrada no tiene extremo que alargar
modify-combine-pick = Seleccione primero dos o más formas dibujadas cerradas
modify-subtract-status = Restar: haga clic en la forma de la que recortar las seleccionadas (Esc termina)
modify-construction-on = Las próximas formas dibujadas son geometría auxiliar (K lo desactiva).
modify-construction-off = Las próximas formas dibujadas son formas normales.
modify-array-pick = Seleccione primero las formas dibujadas que copiar
modify-array-status = Matriz: ajuste las copias en Selección y luego Crear (Esc termina)
modify-polar-status = Matriz polar: haga clic en el centro, ajuste las copias en Selección y luego Crear (Esc termina)
array-columns = Columnas
array-rows = Filas
array-dx = Separación de columnas
array-dy = Separación de filas
array-count = Número
array-center = Centro
array-angle = Ángulo
array-angle-hover = 360° reparte las copias por igual alrededor; menos pone la primera y la última en sus extremos; negativo gira en sentido horario
array-step = Paso
array-step-hover = De una copia a la siguiente, en X y en Y
array-rotate = Girar las copias
array-create = Crear
arrange-align = Alinear
arrange-left = Lados izquierdos alineados
arrange-centre = Centros alineados, en horizontal
arrange-right = Lados derechos alineados
arrange-top = Partes superiores alineadas
arrange-middle = Centros alineados, en vertical
arrange-bottom = Partes inferiores alineadas
arrange-stock = Al material en bruto
arrange-stock-hover = Alinear las formas con los lados o el centro del material en bruto en lugar de entre sí
arrange-first-hover = La primera forma elegida se queda quieta; las demás se alinean con ella
arrange-all-hover = Alineadas con el recuadro que las rodea a todas: ninguna forma se eligió primero
arrange-distribute = Distribuir
arrange-across = Huecos iguales en horizontal; la de más a la izquierda y la de más a la derecha se quedan
arrange-up = Huecos iguales en vertical; la más baja y la más alta se quedan

# Dibujar > Marco… (docs/specs/shape-library.md §5)
modify-frame-status = Marco alrededor de la selección: ajústalo en Selección y luego Añadir (Esc termina)
modify-frame-size-status = Marco a un tamaño: ajústalo en Selección, o selecciona lo que rodea (Esc termina)
frame-title = Marco
frame-around = Alrededor de la selección, centrado en ella.
frame-to-size = A un tamaño, centrado en el material en bruto.
frame-margin = Margen
frame-margin-hover = Del rectángulo de la selección a la línea más interior
frame-width = Ancho
frame-height = Alto
frame-corner = Esquina
frame-corner-hover = El tamaño de las esquinas: el redondeo, la muesca, el escalón o el chaflán, cuánto sube el arriba o el abajo, el abombado de la placa, la V del estandarte
frame-corner-auto = auto ({ $size })
frame-corner-auto-hover = Ajustarlo tú; desactivado: una décima parte del lado más corto
frame-borders = Bordes
frame-gap = Separación
frame-gap-hover = Del contorno al primer borde, y entre bordes
frame-layer = Capa
frame-border-layer = Capa de los bordes
frame-size = { $width } × { $height }
frame-add = Añadir
frame-kind-rectangle = Rectángulo
frame-kind-rounded = Redondeado
frame-kind-notched = Con muescas: esquinas entrantes en cuarto de círculo
frame-kind-chamfered = Achaflanado
frame-kind-oval = Óvalo
frame-kind-arched = Arco arriba
frame-kind-plaque = Placa: los lados cortos abombados hacia fuera
frame-kind-stepped = Escalonado: esquinas recortadas en cuadrado
frame-kind-double-arch = Arco arriba y abajo
frame-kind-gable = Frontón: arriba en punta
frame-kind-shield = Escudo
frame-kind-banner = Estandarte: extremos en horquilla
frame-kind-octagon = Octógono
frame-corners = Esquinas
frame-corners-sharp = Vivas
frame-corners-round = Redondas
frame-corners-notch = Muesca
frame-corners-chamfer = Chaflán
frame-corners-step = Escalón
frame-border-corners = Esquinas de los bordes
frame-border-corners-same = Como el contorno
frame-border-corners-hover = Las esquinas propias de las líneas de borde, a la misma separación; como el contorno: siguen su forma
frame-double = Líneas dobles
frame-double-hover = Cada borde dos ranuras, con un nervio tan ancho como una ranura entre ellas
frame-border-width = Ancho de ranura
frame-border-width-hover = Qué ancho tiene la ranura de un borde en la superficie (el ancho de la fresa en V a la profundidad que corta). El margen se mide hasta su borde interior; 0: hasta la línea.
frame-live-title = Marco
frame-live-follows = { $texts ->
    [0] Sigue { $others ->
        [one] una forma
       *[other] { $others } formas
    }: se vuelve a dibujar cuando cambian.
    [one] Sigue su texto: se vuelve a dibujar cuando cambian las palabras, la fuente o el tamaño.
   *[other] Sigue { $texts } textos: se vuelve a dibujar cuando cambian.
}
frame-live-fixed = Dibujado a un tamaño.
frame-detach = Separar
frame-detach-hover = Convierte el marco en formas simples que no siguen nada. Cambiar a mano una de sus formas hace lo mismo.
draw-status-rectangle-centre-start = Dibujando un rectángulo por su centro: haz clic en el centro (cuadrícula { $grid }, Esc cancela)
draw-status-ellipse-centre-start = Dibujando una elipse por su centro: haz clic en el centro (cuadrícula { $grid }, Esc cancela)
draw-status-rectangle-centre = Dibujando un rectángulo de { $length } x { $width }: haz clic en una esquina (cuadrícula { $grid }, Esc cancela)
draw-status-rectangle-aligned-start = Dibujando un rectángulo alineado: haz clic en un extremo de un borde (cuadrícula { $grid }, Esc cancela)
draw-status-rectangle-aligned-edge = Dibujando un rectángulo alineado, borde de { $length }: haz clic en el otro extremo del borde (cuadrícula { $grid }, Esc cancela)
draw-status-rectangle-aligned = Dibujando un rectángulo alineado de { $length } x { $width }: haz clic para dar su ancho, o escríbelo (cuadrícula { $grid }, Esc cancela)
draw-variant-rectangle-corners = Dos esquinas
draw-variant-ellipse-corners = Dos esquinas
draw-variant-rectangle-centre = Centro y esquina
draw-variant-ellipse-centre = Centro y esquina
draw-variant-rectangle-aligned = Alineado (tres puntos)
draw-circle-on-a-line = los tres puntos están en una línea: ningún círculo pasa por ellos
draw-status-circle-two-start = Dibujando un círculo por dos puntos: haz clic en un extremo de un diámetro (cuadrícula { $grid }, Esc cancela)
draw-status-circle-two = Dibujando un círculo de diámetro { $diameter }: haz clic en el otro extremo del diámetro (cuadrícula { $grid }, Esc cancela)
draw-status-circle-three-start = Dibujando un círculo por tres puntos: haz clic en un primer punto del círculo (cuadrícula { $grid }, Esc cancela)
draw-status-circle-three-second = Dibujando un círculo por tres puntos: haz clic en un segundo punto del círculo (cuadrícula { $grid }, Esc cancela)
draw-status-circle-three = Dibujando un círculo de radio { $radius }: haz clic en un tercer punto del círculo (cuadrícula { $grid }, Esc cancela)
draw-variant-circle-centre = Centro y radio
draw-variant-circle-two = Dos puntos (un diámetro)
draw-variant-circle-three = Tres puntos
draw-no-size-arc = el arco no tendría tamaño: gira desde el inicio
draw-status-arc-centre-start = Dibujando un arco por su centro: haz clic en el centro (cuadrícula { $grid }, Esc cancela)
draw-status-arc-centre-radius = Dibujando un arco de radio { $radius }: haz clic donde empieza (cuadrícula { $grid }, Esc cancela)
draw-status-arc-centre = Dibujando un arco de radio { $radius }, { $angle }°: haz clic donde termina, o escribe <ángulo; gira al revés para el otro lado (cuadrícula { $grid }, Esc cancela)
draw-status-polygon-side-start = Dibujando un polígono por un lado: haz clic en el centro (cuadrícula { $grid }, Esc cancela)
draw-status-polygon-side = Dibujando un polígono de { $flats } entre caras: haz clic en el medio de un lado (cuadrícula { $grid }, Esc cancela)
draw-status-polygon-edge-start = Dibujando un polígono sobre un borde: haz clic en un extremo de un lado (cuadrícula { $grid }, Esc cancela)
draw-status-polygon-edge = Dibujando un polígono, lado { $length }: haz clic en el otro extremo del lado; el polígono queda a su izquierda (cuadrícula { $grid }, Esc cancela)
draw-variant-arc-three = Tres puntos
draw-variant-arc-centre = Centro, inicio, fin
draw-variant-polygon-corner = Centro y vértice
draw-variant-polygon-side = Centro y lado
draw-variant-polygon-edge = Sobre un borde
draw-status-spline-start = Dibujando un spline de { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }: haz clic en el primer punto (cuadrícula { $grid }, Esc cancela)
draw-status-spline = Dibujando un spline de { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }: haz clic en el siguiente punto; la curva pasa por cada uno. Enter o doble clic lo termina abierto, el primer punto lo cierra, Backspace quita el último punto (cuadrícula { $grid }, Esc cancela)
draw-spline-too-short = un spline necesita al menos 2 puntos
modify-mirror-pick = Simetría: haga clic en las formas dibujadas a reflejar (Ctrl añade), luego en el eje (Esc termina)
modify-mirror-first = Simetría: haga clic en el primer punto del eje, o en una línea recta que sirva de eje (Esc termina)
modify-mirror-second = Simetría: haga clic en el segundo punto del eje; Mayús lo mantiene en pasos de 15° (Esc termina)
modify-mirror-keep = Conservar el original
modify-mirror-keep-hover = Marcado: añade copias reflejadas, y une una mitad cuyos extremos están en el eje con su reflejo en una sola forma. Desmarcado: voltea las formas en su sitio
modify-scale-pick = Escalar: haga clic en lo que va a escalar (Ctrl añade) y luego en dos puntos (Esc termina)
modify-scale-first = Escalar: haga clic en el primer punto de una longitud; se queda donde está (Esc termina)
modify-scale-second = Escalar: haga clic en el segundo punto de la longitud; Mayús la mantiene en pasos de 15° (Esc vuelve atrás)
modify-scale-third = Escalar: escriba la nueva longitud y pulse Intro, o haga clic en un punto a esa distancia del primero (Esc vuelve atrás)
modify-scale-done = Escalado ×{ $factor }.
draw-no-size-slot-arc = la ranura en arco no tendría ancho, sería más ancha de lo que permite su radio, o sus extremos se tocarían
draw-status-slot-arc-start = Dibujando una ranura en arco: haz clic en el centro de su arco (cuadrícula { $grid }, Esc cancela)
draw-status-slot-arc-radius = Dibujando una ranura en arco de radio { $radius }: haz clic donde empieza su línea central (cuadrícula { $grid }, Esc cancela)
draw-status-slot-arc-end = Dibujando una ranura en arco de radio { $radius }, { $angle }°: haz clic donde termina, o escribe <ángulo; gira al revés para el otro lado (cuadrícula { $grid }, Esc cancela)
draw-status-slot-arc = Dibujando una ranura en arco de ancho { $width }: haz clic para dar su ancho, o escríbelo (cuadrícula { $grid }, Esc cancela)
draw-variant-slot-straight = Recta (dos extremos)
draw-variant-slot-arc = En arco (centro, extremos, ancho)

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = Dibujando una polilínea, { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }, un arco de radio { $radius } a continuación del último lado: haga clic donde termina; L dibuja líneas, Intro o doble clic la termina abierta, el primer punto la cierra, Retroceso quita el último punto (rejilla { $grid }, Esc cancela)
draw-status-polyline-arc-first = Dibujando una polilínea, { $count ->
        [one] { $count } punto
       *[other] { $count } puntos
    }: un arco necesita un lado del que seguir, así que el primer lado es una línea (empiece en el extremo de una forma para seguirla); haga clic en el siguiente punto (rejilla { $grid }, Esc cancela)
