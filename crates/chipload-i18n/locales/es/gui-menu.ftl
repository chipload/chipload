# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = Idioma
menu-language-system = Sistema
menu-language-review = { $language } (falta revisión)
# File menu.
menu-new-project = Nuevo…
menu-open = Abrir…
menu-open-recent = Abrir reciente
# Empties the list of recent projects.
menu-clear-list = Vaciar lista
menu-import-dxf = Importar DXF, SVG o STL…
menu-import-image = Importar imagen…
menu-import-image-hover = Vectorizar una imagen en formas, para tallado en V
menu-open-path = Abrir ruta…
menu-import-image-path = Importar imagen desde ruta…
menu-several-dxfs = Varios archivos de dibujo: actualiza uno desde el Navegador (clic derecho en él)
menu-add-dxf = Añadir DXF o SVG al proyecto…
menu-add-dxf-hover = Un DXF o SVG en este proyecto, junto a lo que ya hay: colocado y actualizado por separado
menu-add-dxf-path = Añadir DXF o SVG desde ruta…
menu-save = Guardar
menu-save-as = Guardar como…
menu-save-path = Guardar en ruta…
menu-export = Exportar código G
menu-export-as = Exportar código G como…
menu-export-all = Exportar todas las sujeciones…
menu-export-all-hover = El código G y la hoja de preparación de cada sujeción de una vez, llamados -S1, -S2 …; no se escribe nada si alguna sujeción no se calcula
menu-export-path = Exportar código G a ruta…
menu-export-dxf = Exportar dibujo como DXF…
menu-export-dxf-hover = Las formas que muestra el lienzo, en sus capas, para un láser, un programa CAD o un presupuesto
menu-construction = Auxiliar
menu-construction-hover = Geometría auxiliar: se muestra punteada y sirve para forzar el cursor, pero nunca se corta. Para líneas y círculos guía
menu-toggle-construction = Geometría auxiliar sí o no
menu-quit = Salir

# Edit: undo, and the selected drawn shapes.
menu-undo = Deshacer
menu-redo = Rehacer
menu-only-drawn = Solo formas dibujadas; las importadas solo cambian con su archivo
menu-copy = Copiar
menu-paste = Pegar
menu-mirror-left-right = Simetría izquierda–derecha
menu-mirror-up-down = Simetría arriba–abajo
menu-mirror-hover = Voltear las formas dibujadas seleccionadas respecto al centro de su recuadro
menu-delete-shapes = Eliminar
menu-delete-shapes-hover = Elimina lo seleccionado: formas dibujadas, o un texto, una imagen o un DXF entero; una forma suelta de un dibujo importado solo cambia con su archivo
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = Copiar como selector

# Job menu.
menu-cancel-generation = Cancelar cálculo
menu-generate = Calcular

# View menu.
menu-fit-view = Ajustar vista
menu-top-view = Vista superior
menu-measure = Medir
menu-measure-hover = Dos clics dan la distancia, ΔX, ΔY y el ángulo
menu-3d-view = Vista 3D
menu-z-scale = Escala Z en 3D
menu-reverse-orbit = Invertir el giro izquierda-derecha en 3D
menu-reverse-orbit-hover = Arrastrar a izquierda o derecha mueve la vista alrededor del modelo, como hacía Chipload antes, en lugar de girar el modelo con el ratón
menu-sim-detail = Detalle de la simulación
menu-sim-detail-normal = Normal
menu-sim-detail-fine = Fino
menu-sim-detail-hover = Fino: celdas más pequeñas, hasta 16 millones, así que la simulación tarda hasta diez veces más. En 3D, acerque la vista para ver el detalle.
menu-show-grid = Mostrar cuadrícula
menu-snap = Ajustar a la cuadrícula y a las formas
menu-show-grid-hover = Líneas en la cuadrícula de ajuste, una más marcada cada diez
menu-show-rulers = Mostrar reglas
menu-show-rulers-hover = Reglas en los bordes superior e izquierdo del lienzo en vista superior: coordenadas del dibujo, con el cursor marcado
menu-show-turn-axis = Mostrar eje de volteo
menu-show-turn-axis-hover = La línea sobre la que se da la vuelta a un tablero de dos caras, discontinua sobre el tablero
menu-show-legend = Mostrar leyenda
menu-fold-panels = Ocultar los paneles
menu-open-panels = Mostrar los paneles
menu-panels-hover = El lienzo más grande: todos los paneles ocultos, y de vuelta como estaban
menu-panels = Paneles
menu-reset-layout = Restablecer la disposición
menu-reset-layout-hover = Los paneles en su sitio inicial: el Navegador a la izquierda, Propiedades y Formas a la derecha, el Informe abajo
menu-auto-update = Actualizar trayectoria automáticamente
menu-auto-update-hover = Calcular solo, medio segundo después de cada cambio
menu-show-toolpath = Mostrar trayectoria
menu-show-toolpath-hover = Oculta la trayectoria para ver el dibujo o el material simulado
menu-show-drawing = Mostrar dibujo
menu-show-drawing-hover = Oculta el dibujo para ver solo el material o la trayectoria
menu-show-images = Mostrar imágenes
menu-show-images-hover = Las imágenes vectorizadas en formas, tenues sobre el material
# The stock: the material being cut, as the simulation shows it.
menu-simulate = Simular
menu-simulation-hint = Muestra el material como lo deja el programa: cada movimiento cortado con la forma de la herramienta (más oscuro es más profundo; rojo es por debajo del material). Solo visualización.
# The unit's name, as a choice next to "mm".
menu-units-inch = pulgadas
# Draw menu.
menu-draw-circle = Círculo
menu-draw-rectangle = Rectángulo
menu-draw-ellipse = Elipse
menu-draw-polyline = Polilínea
menu-draw-text = Texto
menu-draw-text-hover = Escribe un texto y luego haz clic donde empieza
menu-draw-frame = Marco…
menu-draw-frame-hover = Un marco para un letrero: alrededor de la selección o a un tamaño, con bordes
menu-frame-selection = Marco alrededor de la selección…
menu-frame-selection-hover = Un marco alrededor de las formas seleccionadas, solo dibujado: sin operaciones. ASISTENTES > Letrero crea un letrero completo
menu-wizard-sign = Nuevo letrero…
menu-wizard-sign-hover = Un letrero entero en un paso: las palabras, un marco que las sigue y cada operación que lo corta
menu-wizard-two-sided = Dos caras…
menu-wizard-two-sided-hover = Un reverso para el tablero con sus pasadores en un paso, o el reverso existente cambiado
menu-wizard-relief = Relieve…

# Help menu.
menu-user-guide = Guía del usuario
menu-shortcuts = Atajos de teclado
menu-about = Acerca de y licencias

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = pieza { $part } de { $count }
menu-status-all-parts = todas las piezas
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = ciclo { $time }
menu-status-time-hover = Tiempo de ciclo estimado (el informe tiene los detalles)
menu-status-active-part = pieza activa: { $name }
menu-status-active-part-hover = Las operaciones nuevas van a la pieza activa (Navegador, clic derecho en una pieza)
menu-status-units-hover = Las longitudes se muestran en estas unidades (Vista > Unidades)
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = cuadrícula { $step }
menu-status-grid-hover = El paso de la cuadrícula: al dibujar, los clics se ajustan a ella (G la oculta)
menu-status-post-hover = El postprocesador (Máquina)
# Pieces in all, from every part that is cut.
menu-status-pieces = { $count ->
    [one] { $count } unidad
   *[other] { $count } unidades
}
menu-status-copies = { $count ->
    [one] cortada una vez
   *[other] cortada { $count } veces
}
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = (trabajo X { $x }  Y { $y })
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — ajustado a { $target }
menu-generating = Calculando…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = Arrastrando a ({ $x }, { $y }){ $snapped } (Alt: sin ajuste; Shift: pasos de 15°; en un segmento, Ctrl inserta un punto y Shift lo curva)
menu-dragging-instance = Moviendo la instancia (Shift: pasos de 15°; Esc la devuelve)
menu-status-hint = [Espacio+arrastrar] mueve la vista · un [clic] selecciona un dibujo, imagen, texto o grupo entero · [doble clic] un contorno · [Ctrl+clic] añade o deja fuera · [Esc] borra la selección
menu-status-simulate-hint = Simular: [arrastrar] desplaza (3D: gira) · clic en el número de una operación la abre · [F6] vuelve a Editar
menu-join-ends = Unir extremos…
menu-join-ends-hover = Unir en una las polilíneas y splines dibujados abiertos cuyos extremos casi se tocan: las seleccionadas, o todas si no hay ninguna seleccionada
menu-join-ends-disabled-hover = No hay formas dibujadas. Las formas de un DXF se pueden unir una vez descompuesto (clic derecho sobre él en el Navegador).
menu-draw-arc = Arco
menu-draw-slot = Ranura
menu-draw-polygon = Polígono
menu-polygon-sides = Lados
menu-polygon-star = Estrella
menu-polygon-star-hover = Dibujar una estrella: una esquina interior entre cada dos puntas; Lados pasa a ser el número de puntas
menu-polygon-inner = Interior
menu-polygon-inner-hover = La distancia de las esquinas interiores al centro, como parte del radio: 0,382 la estrella clásica de cinco puntas, 0,5 una gruesa, 0,2 una delgada
menu-modify-offset = Desfase
menu-modify-fillet = Redondeo
menu-modify-chamfer = Chaflán
menu-modify-trim = Recortar
menu-modify-extend = Alargar
menu-modify-break = Partir
menu-modify-union = Unir
menu-modify-subtract = Restar
menu-modify-intersect = Intersecar
menu-modify-array = Matriz
menu-modify-polar-array = Matriz polar

menu-bar-file = Archivo
menu-bar-edit = Editar
menu-bar-view = Vista
menu-bar-draw = Dibujar
menu-bar-modify = Modificar
menu-bar-operation = Operación
menu-bar-wizards = Asistentes
menu-bar-library = Biblioteca
menu-bar-help = Ayuda
menu-preferences = Preferencias…
menu-preferences-hover = Preferencias en el Navegador, debajo de la Biblioteca: unidades, idioma, tema de color, hoja de preparación, actualizar automáticamente
menu-draw-spline = Spline
menu-modify-mirror = Simetría respecto a un eje
menu-modify-scale = Escalar por una longitud
menu-polyline-radius = Radio
menu-polyline-radius-hover = Cada esquina de la polilínea que se dibuja se redondea con este radio (0: viva); una esquina con lados demasiado cortos recibe el mayor que cabe
menu-polyline-line = Línea
menu-polyline-line-hover = Los siguientes lados son líneas rectas
menu-polyline-arc = Arco
menu-polyline-arc-hover = Los siguientes lados son arcos, cada uno sigue suavemente al anterior; el clic fija dónde termina

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = Cortar
edit-menu-paste-here-hover = Pegar aquí las formas copiadas, centradas
edit-menu-layer = Capa
edit-menu-new-layer = Capa nueva…
edit-menu-new-layer-hover = Escriba un nombre y pulse Intro: las formas dibujadas seleccionadas pasan a esa capa
edit-menu-layer-moved = { $count ->
    [one] La forma está ahora en la capa «{ $layer }».
   *[other] { $count } formas están ahora en la capa «{ $layer }».
}
edit-menu-layer-refused = No se puede cambiar la capa
edit-menu-properties = Propiedades
edit-menu-properties-hover = Mostrar la selección en el panel Propiedades
edit-menu-delete-points = { $count ->
    [one] Borrar punto
   *[other] Borrar { $count } puntos
}
edit-menu-start-here = Empezar el corte aquí
edit-menu-start-here-hover = Cada operación que corta este contorno empieza en este punto
edit-menu-start-here-disabled-hover = Ninguna operación con punto de inicio corta este contorno
edit-menu-delete-segment = Borrar segmento
edit-menu-delete-segment-hover = Quita este segmento: en un extremo la polilínea se acorta, en medio se vuelve dos, una cerrada se abre aquí
edit-menu-delete-segment-disabled-hover = Clic derecho en un segmento de una polilínea. Un rectángulo, polígono, círculo, elipse o spline necesita antes Convertir en polilínea
edit-menu-segment-deleted = Segmento de S{ $id } borrado
edit-menu-segment-split = S{ $id } ahora son dos: S{ $new } es la pieza nueva
edit-menu-points-least = La forma necesita al menos { $least } puntos: borrar estos dejaría menos
edit-menu-points-deleted = { $count ->
    [one] Punto borrado.
   *[other] { $count } puntos borrados.
}
edit-menu-points-refused = No se pueden borrar los puntos
edit-menu-started-here = El corte empieza ahora en el punto.
edit-menu-make-points = Convertir en polilínea
edit-menu-make-points-hover = Una polilínea del mismo contorno, con sus puntos editables uno a uno; conserva su número, así que sus operaciones la siguen cortando
edit-menu-points-made = S{ $id } es ahora una polilínea: arrastre sus puntos o edítelos en su formulario
edit-menu-points-not-made = No se puede convertir en polilínea
