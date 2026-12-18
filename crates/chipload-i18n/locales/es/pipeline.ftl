# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses, planning notes, the time estimate, chip loads and the
# drawing's facts. A length or feed argument brings its own unit ("12.5 mm",
# "1200 mm/min").

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = el postprocesador { $post } solo escribe código G en mm (su configuración no incluye "{ $units }" en units)

## Planning notes

pipeline-drawing-outside-stock = El dibujo se sale del material en bruto
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = Las { $count } instancias cortan de X{ $x0 } a { $x1 }, de Y{ $y0 } a { $y1 }, fuera del material en bruto ({ $stock_x } × { $stock_y }); revise el material en bruto o las instancias de la pieza.
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = Pieza { $part }: las { $count } instancias cortan de X{ $x0 } a { $x1 }, de Y{ $y0 } a { $y1 }, fuera del material en bruto ({ $stock_x } × { $stock_y }); revise el material en bruto o las instancias de la pieza.
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label }: la capa "{ $layer }" está en { $sources }; se cortan todas. Limítala a una (selecciona la capa bajo ese DXF en el Navegador)
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } y { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = imagen { $id }
pipeline-source-drawn = formas dibujadas

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } s
pipeline-duration-minutes = { $minutes } min { $seconds } s
pipeline-duration-hours = { $hours } h { $minutes } min
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = Tiempo estimado: { $total } (corte { $cutting }, rápidos { $rapids }, husillo { $spindle }){ $changes ->
    [0] {""}
    [one] , más { $changes } cambio de herramienta
   *[other] , más { $changes } cambios de herramienta
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}Pieza { $number } ({ $name }): { $time }
pipeline-estimate-part-counted = {"  "}Pieza { $number } ({ $name }): { $time }; { $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label }: { $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label }: { $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}Archivo { $number }: { $time }
pipeline-counts = corte { $cutting }, penetración { $plunging }, rápidos { $rapids }, { $lifts ->
    [one] { $lifts } subida
   *[other] { $lifts } subidas
}
pipeline-estimate-counts = {"  "}En total: { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label }: { $time }; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }: { $time }; { $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}A los avances programados (rápidos a { $rate }, supuesto: fija el avance máximo de la máquina para una mejor estimación); la aceleración y las esquinas alargan el tiempo real.
pipeline-estimate-rapids = {"  "}A los avances programados (rápidos al avance máximo de la máquina, { $rate }); la aceleración y las esquinas alargan el tiempo real.

## Chip load

pipeline-chip-load-title = Avance por diente (al avance de corte):
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label }: { $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = fija los filos de la herramienta para ver el avance por diente
pipeline-chip-load-no-rpm = fija la velocidad del husillo de la herramienta para ver el avance por diente
pipeline-chip-load-no-tool = sin herramienta
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = Avance por diente: el grosor de viruta que arranca cada filo, avance / (velocidad del husillo × filos). Demasiado fino y la herramienta roza y se calienta; demasiado grueso y puede romperse. Depende del material, la herramienta y la máquina; como guía aproximada, la madera y los plásticos con herramientas de { $small_tool }–{ $large_tool } suelen admitir { $wood_low }–{ $wood_high }, el aluminio { $aluminium_low }–{ $aluminium_high }. Consulta los datos del fabricante de la herramienta.

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = Unidades: { $units } ({ $from ->
    [dxf] del DXF
    [svg] del SVG
   *[user] elegidas por ti
})
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = Extensión: X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = Importado: { $items }
pipeline-report-flattened = Aplanado: { $items }
pipeline-report-ignored = Ignorado: { $items }
pipeline-report-no-issues = Incidencias: ninguna
pipeline-report-issues = Incidencias ({ $count }):
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] aviso
   *[error] error
}] { $issue }
pipeline-report-issue-on = { $issue } (contorno { $contour })
pipeline-report-contours = Contornos ({ $count }):
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } capa { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] abierto
    [invalid] NO VÁLIDO
    [hole] agujero
   *[outer] exterior
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = línea { $line }: { $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = archivo { $file }: { $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = archivo { $file }, línea { $line }: { $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = La comprobación del código G falló:
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = El dibujo (X{ $x0 } a { $x1 }, Y{ $y0 } a { $y1 }) se sale del material en bruto ({ $width } × { $length }); revisa el material en bruto de la sujeción.

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = el proyecto tiene { $count } DXF ({ $dxfs }): indica cuál colocar
pipeline-no-dxf = no hay DXF { $id }
pipeline-place-nothing-imported = el proyecto no tiene ningún dibujo importado que mover
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = el dibujo importado
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = no se puede mover el dibujo ({ $dx }, { $dy })
pipeline-place-already-there = El dibujo ya está ahí; no se movió nada.
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = Se giró { $what } { $degrees }° en sentido { $direction ->
    [ccw] antihorario
   *[cw] horario
}
pipeline-place-reset = Se devolvió { $what } a donde lo tiene el DXF
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = Se escaló { $what } ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled } (ahora { $width } × { $height })
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = Se movió { $what } X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done }; ahora está { $placement }.
pipeline-place-moved-starts = { $count ->
    [one] Se movió { $count } punto de inicio con él.
   *[other] Se movieron { $count } puntos de inicio con él.
}
pipeline-place-moved-corners = { $count ->
    [one] Se movió { $count } elección de esquina con él.
   *[other] Se movieron { $count } elecciones de esquina con él.
}
pipeline-place-moved-tabs = { $count ->
    [one] Se movió { $count } puente colocado a mano con él.
   *[other] Se movieron { $count } puentes colocados a mano con él.
}
pipeline-place-drawn-stay = Las formas dibujadas en Chipload se quedan donde están.
pipeline-place-other-dxfs-stay = Los demás DXF se quedan donde están.
pipeline-place-work-zero-stays = El cero pieza se queda en el punto X{ $x }, Y{ $y }; comprueba que sigue donde lo quieres.
pipeline-place-margin = el margen debe ser 0 o más, es { $got }
pipeline-place-stock-follows = el material en bruto está centrado en el dibujo y lo sigue, así que alinear el dibujo con él no cambia nada: elige primero una posición del material en el origen del dibujo
pipeline-cut-outline = Contorno del corte: { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, con la herramienta): el material más pequeño que contiene el trabajo.
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = el giro debe ser un número de grados, es { $got }
pipeline-place-scale = la escala debe ser un número mayor que 0, es { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = eso escalaría el dibujo ×{ $factor } respecto al DXF; debe quedar entre ×{ $min } y ×{ $max }
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = { $what ->
    [height] la altura
   *[width] el ancho
} debe ser mayor que 0, es { $got }
pipeline-place-no-size = el dibujo importado no tiene { $what ->
    [height] altura
   *[width] ancho
} que escalar
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = como en el DXF
pipeline-placement-from-dxf = { $parts } respecto al DXF
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = escalado ×{ $factor }
pipeline-placement-turned = girado { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = movido X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count ->
    [one] { $count } forma de splines o elipses se aproximó
   *[other] { $count } formas de splines o elipses se aproximaron
} con una tolerancia de { $within } al tamaño anterior; escaladas ×{ $factor }, pueden desviarse hasta { $off } de sus curvas. Actualiza desde el DXF para volver a aproximarlas a este tamaño.
pipeline-scale-contours = { $was ->
    [one] { $was } contorno cerrado
   *[other] { $was } contornos cerrados
} antes, { $now } ahora: los huecos de hasta { $within } se unen al nuevo tamaño. Revisa el informe de importación y las selecciones de las operaciones.
# --units is an option of the command line.
pipeline-scale-units = Si las unidades del DXF están mal, fíjalas al actualizar (--units), para que el proyecto las registre.

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = Se añadió { $file } como { $kind } { $id } "{ $name }": { $count } { $count ->
    [one] forma
   *[other] formas
}.
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count ->
    [one] La operación { $operations } sigue cortando solo { $name }: el DXF nuevo también tiene sus capas.
   *[other] Las operaciones { $operations } siguen cortando solo { $name }: el DXF nuevo también tiene sus capas.
}
pipeline-dxf-removed = Se eliminó el { $kind } { $id } "{ $name }" y { $count ->
    [one] su { $count } forma
   *[other] sus { $count } formas
}.
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label }: las formas { $shapes } ya no existen; vuelve a elegir su geometría
pipeline-dxf-gone = { $label }: su DXF ya no está; vuelve a elegir su geometría
pipeline-dxf-updated = Actualizado desde { $file }: { $unchanged } sin cambios, { $changed } cambiadas, { $added } añadidas, { $removed } eliminadas.
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = Colocado como antes: { $placement }.
pipeline-dxf-geometry-changed = { $label }: la geometría cambió (formas { $shapes }); revisa su trayectoria
pipeline-dxf-layer-updated = { $label }: la capa { $layer } usa ahora el dibujo actualizado; revisa su trayectoria

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = Operación { $number }: { $count ->
    [one] se volvió a encontrar su { $count } forma excluida
   *[other] se volvieron a encontrar sus { $count } formas excluidas
}.
pipeline-left-out-lost = Operación { $number }: { $count ->
    [one] no se volvió a encontrar { $count } forma excluida
   *[other] no se volvieron a encontrar { $count } formas excluidas
}: vuelve a elegir las formas que excluir.
pipeline-no-image = no hay imagen { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = al escribir la imagen: { $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images: no se puede leer el archivo guardado de la imagen { $id }: { $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = Se vectorizó { $file } ({ $width } × { $height }, umbral { $threshold }{ $picked ->
    [yes] , elegido
   *[no] {""}
}): { $count } { $lines ->
    [yes] { $count ->
        [one] línea central
       *[other] líneas centrales
    }
   *[no] { $count ->
        [one] forma
       *[other] formas
    }
} en la capa { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }): sin vectorizar, un fondo sobre el que dibujar
pipeline-image-nothing-black = Nada es negro: cambia el umbral, o invierte si la imagen es clara sobre oscuro.
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = Trazos de { $narrow } a { $wide } de ancho: córtalos con un seguir trayectoria.
pipeline-image-closed-lines = { $count ->
    [one] { $count } línea cerrada: un contorneado o una cajera puede cortar alrededor de ella, como de cualquier contorno.
   *[other] { $count } líneas cerradas: un contorneado o una cajera puede cortar alrededor de ellas, como de cualquier contorno.
}
pipeline-image-dots = { $count ->
    [one] Se omitió { $count } punto demasiado pequeño para una línea central.
   *[other] Se omitieron { $count } puntos demasiado pequeños para una línea central.
}
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count ->
    [one] Se descartó { $count } mota menor que { $area } mm².
   *[other] Se descartaron { $count } motas menores que { $area } mm².
}
pipeline-image-black-at-border = El negro toca el borde de la imagen y se cierra a lo largo de él; si es el fondo, invierte.
pipeline-image-without-arcs = { $count ->
    [one] { $count } forma se conserva como líneas: sus arcos quedaban demasiado cerca de otra forma.
   *[other] { $count } formas se conservan como líneas: sus arcos quedaban demasiado cerca de otra forma.
}
pipeline-image-unsimplified = { $count ->
    [one] { $count } forma se conserva tal como se vectorizó: el suavizado la hacía cruzarse.
   *[other] { $count } formas se conservan tal como se vectorizaron: el suavizado las hacía cruzarse.
}
pipeline-no-text = no hay texto { $id }
pipeline-no-group = no hay grupo { $id }
pipeline-group-imported = la forma { $shape } pertenece a un DXF o una imagen, que mantiene sus formas juntas: solo se agrupan formas dibujadas y textos
pipeline-group-no-name = un grupo necesita un nombre
pipeline-ungroup-cut-texts = la operación { $op } corta el grupo «{ $name }», que tiene textos: elige antes de nuevo sus formas, o saca los textos del grupo
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text }: no se pudieron unir los contornos superpuestos de las letras: { $error }
pipeline-text-arc-long = la línea { $line } de { $text } es más larga que su círculo ({ $round } de vuelta): haga mayor el radio, o menor el texto
pipeline-text-arc-centre = la línea { $line } de { $text } llegaría al centro de su círculo: haga mayor el radio
pipeline-text-along-long = la línea { $line } de { $text } mide { $length }, más que la forma que sigue ({ $shape } ahí): haga el texto más pequeño, o muévalo a lo largo
pipeline-text-along-offset = la línea { $line } de { $text } está a { $offset } de la forma que sigue, lo que no deja línea donde la forma se curva más: reduzca el desplazamiento o el interlineado
pipeline-text-along-tight = La línea { $line } de { $text } pasa por una curva más cerrada que la altura de sus letras (radio { $radius }): sus letras se juntan ahí y pueden solaparse.
pipeline-text-along-stays = { $text } conserva sus letras donde están; no puede seguir su forma: { $why }
pipeline-text-along-let-go = { $text } ya no sigue la forma { $shape }, que ya no existe: se escribe recto donde estaba.
pipeline-shape-followed = hay textos a lo largo de la forma { $id } ({ $texts }): añada --straighten-texts para escribirlos rectos donde están y luego quitarla
pipeline-text-font-missing = La fuente «{ $font }» no está en este ordenador. { $text } conserva sus letras y se corta tal cual; para cambiar sus palabras o su tamaño, elige otra fuente.
pipeline-text-no-font = No hay ninguna fuente «{ $font }» en este ordenador. Integradas: { $fonts }; `chipload text fonts` también lista las del ordenador.
pipeline-text-moved = Se movió { $text }: { $count } { $count ->
    [one] letra
   *[other] letras
} tal cual (su fuente no está en este ordenador)
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = Se escribió { $text } en { $font }, de { $height } de alto ({ $width } × { $tall }): { $count } { $count ->
    [one] forma
   *[other] formas
} en la capa { $layer }.
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } no tiene letra para "{ $missing }": se omite.
pipeline-text-missing-arabic = { $font } no tiene letras árabes: «{ $missing }» omitido. Elija Noto Naskh Arabic o Noto Kufi Arabic.
pipeline-text-dropped = { $count ->
    [one] Se omitió { $count } contorno demasiado pequeño para cortarlo.
   *[other] Se omitieron { $count } contornos demasiado pequeños para cortarlos.
}

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = el proyecto no tiene la herramienta { $tool }; copia una de tu biblioteca con `tool use`
pipeline-no-tool = el proyecto no tiene la herramienta { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = no hay operación { $number }; el proyecto tiene { $count }
pipeline-name-copy = { $name } (copia)
pipeline-op-move-same = la operación { $number } ya está ahí
pipeline-op-board-surface = el planeado de todo el tablero es de la sujeción y queda el primero en ella
pipeline-tab-no-ring = la operación { $number } no tiene ningún contorno a menos de un diámetro de herramienta de { $at }; `chipload op tabs` lista sus puentes
pipeline-tab-none-there = la operación { $number } no tiene ningún puente a menos de un diámetro de herramienta de { $at }; `chipload op tabs` lista sus puentes
pipeline-tab-no-tabs = la operación { $number } no tiene puentes: solo un contorneado con puentes tiene puentes que colocar
pipeline-corner-none-there = la operación { $number } no tiene ninguna esquina en { $at }; `chipload op corners` lista sus esquinas
pipeline-corner-not-profile-or-pocket = la operación { $number } no tiene esquinas que elegir: solo los contorneados y las cajeras tienen dogbones
pipeline-no-setup = no hay sujeción { $id } en el proyecto
pipeline-setup-name-empty = una sujeción necesita un nombre
pipeline-last-setup = un proyecto necesita al menos una sujeción
pipeline-setup-not-a-back = la sujeción { $id } no es el reverso de otra: indica primero --back-of
pipeline-back-text = { $label } talla el texto { $text } en el reverso: se lee bien desde el anverso, donde está dibujado, así que en el reverso se lee en espejo. Para que se lea bien allí, descomponlo (text explode) y refleja sus formas (shape mirror)
pipeline-mirrored-text = La pieza { $part } está reflejada: su texto { $text } se lee al revés en el tablero, y bien cuando la pieza se da la vuelta boca abajo
pipeline-surface-over-pins = { $label } planea el reverso por encima de los pasadores, { $depth } de profundidad: hunde los pasadores al menos { $depth } bajo la cara del reverso, o la fresa los golpea
pipeline-dowels-there = el anverso ya tiene agujeros de pasador: operación { $number }
pipeline-dowels-none = el anverso no tiene agujeros de pasador que quitar
pipeline-dowels-not-two = la operación de agujeros de pasador corta { $count } círculos, y recolocarlos necesita sus dos: quítalos y añádelos de nuevo
pipeline-dowels-missing = { $back } se recoloca con pasadores, y { $front } no tiene agujeros de pasador para ellos: añádelos, o apoya el tablero en una esquina de tope
pipeline-dowels-no-shapes = no hay formas en el tablero junto a las que poner los agujeros de pasador
pipeline-dowels-tight = solo hay { $room } entre los cortes y el borde del tablero en el eje de giro, y un agujero de pasador necesita { $needed }: los agujeros se hacen ahí de todos modos; muévelos, o agranda el tablero o reduce los pasadores, si no te conviene
pipeline-dowels-broken = corta un agujero de pasador después de hecho, y el pasador no quedará firme: mueve el agujero por el eje de giro, lejos de los cortes
pipeline-name-dowels = Agujeros de pasador
pipeline-setup-has-parts = la sujeción { $name } tiene { $count } pieza(s); muévelas antes a otra sujeción o quítalas con ella
pipeline-no-setup-cut = ninguna sujeción está activada con algo que cortar
pipeline-not-a-pocket = la operación { $number } no es una cajera; solo las cajeras admiten mecanizado de restos
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = operación { $number }: { $reason }
pipeline-rest-dogbones = tiene dogbones, y los dogbones y el mecanizado de restos aún no se pueden combinar; las esquinas dogbone no necesitan restos
pipeline-rest-not-endmill = la herramienta { $tool } no es una fresa
pipeline-not-a-vcarve = la operación { $number } no es un tallado en V; solo los tallados en V tienen pasada de fondo
pipeline-not-a-relief = la operación { $number } no es un relieve; solo los relieves tienen pasada de desbaste
pipeline-floor-not-endmill = la herramienta { $tool } no es una fresa; una pasada de fondo corta con una fresa
pipeline-rest-before-not-endmill = la herramienta { $tool } anterior no es una fresa
pipeline-rest-not-smaller = la herramienta { $tool } ({ $diameter }) no es más pequeña que la herramienta { $before } ({ $before_diameter }) anterior
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = el proyecto tiene { $count } DXF ({ $dxfs }): indica cuál actualizar
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = el proyecto no tiene ninguna fresa: un planeado necesita una (cópiala con `tool use`)
pipeline-setup-no-parts = La sujeción no tiene pieza donde poner el planeado: añade primero una pieza
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = la herramienta { $tool } es { $type }; un planeado necesita una fresa

## Errors: drawn shapes

pipeline-shape-not-drawable = solo se pueden dibujar círculos, rectángulos y polilíneas
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = la forma { $id } es { $kind }; su tipo no puede cambiar
pipeline-no-shapes-given = no se indicó ninguna forma
pipeline-shape-twice = la forma { $id } se indicó dos veces
pipeline-no-shape = no hay forma { $id }
pipeline-shape-imported-copy = la forma { $id } se importó del DXF; solo las formas dibujadas se pueden copiar o reflejar
pipeline-shapes-no-extent = las formas no tienen extensión
pipeline-shapes-no-item = la biblioteca de formas no tiene «{ $name }»
pipeline-shapes-file-empty = «{ $name }» no tiene formas
pipeline-shapes-nothing-to-save = selecciona formas o textos para guardar
pipeline-shapes-exists = la biblioteca de formas ya tiene «{ $name }»
pipeline-shapes-flat = las formas no tienen ancho ni alto para escalar
pipeline-shapes-group-exists = la biblioteca de formas ya tiene un grupo «{ $name }»
pipeline-shapes-no-group = la biblioteca de formas no tiene un grupo «{ $name }»
pipeline-shapes-group-not-empty = el grupo «{ $name }» no está vacío: mueve o borra primero lo que contiene
pipeline-shapes-file-error = { $path }: { $error }
pipeline-shape-imported-transform = la forma { $id } no es una forma dibujada: solo las formas dibujadas se pueden mover, girar o escalar (descompón primero su DXF)
pipeline-reference-points = los dos puntos están demasiado cerca para medir una longitud entre ellos
pipeline-reference-length = la nueva longitud debe ser mayor que 0, es { $got }
pipeline-stretch-size = el tamaño debe ser mayor que 0, es { $got }
pipeline-stretch-flat = las formas no tienen extensión en ese sentido para estirar
pipeline-construction-imported = la forma { $id } no es una forma dibujada: solo las formas dibujadas pueden ser geometría auxiliar (descompón primero su DXF)
pipeline-construction-used = { $label } nombra geometría auxiliar, que nunca se corta: no puede ejecutarse hasta que corte otras formas.
pipeline-transform-not-numbers = el desplazamiento, el giro y el centro deben ser números
pipeline-shapes-copy-imported = solo se pueden copiar las formas dibujadas, no las importadas
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = la forma { $id } se importó del DXF y no se puede cambiar aquí; cambia el dibujo y usa Actualizar dibujo desde DXF

## Errors: parts and instances

pipeline-no-part = No hay pieza { $id } en el proyecto
# $id is an instance's number in the part (2 on).
pipeline-no-instance = La pieza «{ $part }» no tiene la instancia { $id }
pipeline-part-name-empty = El nombre de una pieza no puede estar vacío
pipeline-part-name-taken = Otra pieza se llama "{ $name }"
pipeline-last-part = Un proyecto necesita al menos una pieza: esta es la última
pipeline-part-has-operations = La pieza { $name } tiene { $count ->
    [one] { $count } operación
   *[other] { $count } operaciones
}: muévelas antes a otra pieza, o elimínalas con ella
pipeline-part-no-operation = No hay operación { $number } en el proyecto
pipeline-part-cuts-nothing = La pieza no corta nada
pipeline-copies-gap = La separación debe ser 0 o más, es { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = el tamaño de celda debe estar entre { $min } y { $max }, es { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = una celda de { $cell } da { $cells } celdas para este material en bruto, más de { $most }; usa una celda mayor
pipeline-simulate-stock-too-large = el material en bruto es demasiado grande para simularlo con celdas de { $cell } (más de { $most } celdas)
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG: { $error }

## Post-processors

pipeline-post-no-settings = no hay carpeta de ajustes, así que no hay postprocesador "{ $name }"
pipeline-post-no-folder = No existe el postprocesador "{ $name }": no está incluido y no hay carpeta posts
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = no hay carpeta posts
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = Nombre: { $name }
pipeline-post-controllers = Para: { $controllers }
pipeline-post-builtin = Incluido
pipeline-post-yours = Tuyo
pipeline-post-settings = Ajustes: { $path }
pipeline-post-template = Plantilla: { $path }
pipeline-post-extension = Extensión de archivo: { $extension }
pipeline-post-decimals = Decimales: { $mm } (mm), { $inch } (inch)
pipeline-post-units-list = Unidades del código G: { $units }
pipeline-post-arcs = Arcos: { $arcs ->
    [arcs] G2/G3
   *[lines] como líneas cortas (G1)
}
pipeline-post-tool-changes = Varias herramientas: { $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = Espera del husillo: { $seconds } s
pipeline-post-no-dwell = Espera del husillo: ninguna

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error } (se usan los valores incluidos por defecto)
pipeline-library-no-profile = no hay ningún perfil de máquina llamado "{ $name }"
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = máquina: { $name } ({ $how ->
    [default] perfil predeterminado
   *[profile] perfil
})
pipeline-library-tool = herramienta { $tool }: { $name } (herramienta predeterminada)
pipeline-library-material = material: { $name } (material predeterminado)
pipeline-library-thickness = espesor del material en bruto: { $thickness } (predeterminado)
pipeline-library-no-tool = no hay ninguna herramienta llamada "{ $name }" en tu biblioteca
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = herramienta { $tool }: { $name }
pipeline-start-no-tools = sin herramientas: añade una en Herramientas antes de generar
pipeline-start-material = material: { $name }
pipeline-start-thickness = espesor del material en bruto: { $thickness }
pipeline-start-board-fit = tablero: ajustado alrededor del dibujo, margen { $margin }
pipeline-start-board-size = tablero: { $x } × { $y }, centrado en el dibujo
# $where is "top" or "bottom".
pipeline-start-z-zero = cero Z: { $where ->
    [bottom] el tablero de sacrificio (la cara inferior)
   *[top] la cara superior del tablero
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = postprocesador "{ $name }": { $error }
pipeline-library-unknown-post = Máquina "{ $name }": este Chipload no tiene el postprocesador "{ $post }"; los proyectos que la usan no pueden generar código G hasta que lo tenga
pipeline-material-chosen = Material: { $name }
pipeline-material-none = El material { $name } ya no está elegido; los avances quedan como están
pipeline-material-op-set = Operación { $op } ({ $name }): avances de { $material }
pipeline-material-tool-speed = La herramienta { $tool } gira a { $rpm } rpm, como indica { $material }
pipeline-material-op-kept = Operación { $op } ({ $name }): la herramienta { $tool } no tiene valores para { $material }; sus avances no cambian
pipeline-material-tool-not-in-library = La herramienta { $tool } no está en tu biblioteca de herramientas: guárdala allí primero (tool save) y luego sus valores podrán ir en un material

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = No se puede escribir la copia de recuperación { $path }: { $reason }
pipeline-recovery-locked = ya está bloqueada

## Dragging a picture's or text's box

pipeline-box-turn-centre = el tirador de giro está en el centro
pipeline-box-no-size = el recuadro no tiene tamaño
# $min is the smallest size, a length.
pipeline-box-too-small = no puede ser menor que { $min }
pipeline-box-no-corner = un recuadro no tiene esquina { $corner }

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name } (herramienta { $tool }, operaciones { $operations })

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = { $kind } { $id } "{ $name }" descompuesto en { $count } { $count ->
    [one] forma dibujada
   *[other] formas dibujadas
}. El proyecto ya no conoce el archivo { $kind }.
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = { $count ->
    [one] La forma { $shapes } estaba en trozos que no se tocan: ahora cada trozo es una forma.
   *[other] Las formas { $shapes } estaban en trozos que no se tocan: ahora cada trozo es una forma.
}
pipeline-explode-circle-start = { $count ->
    [one] El círculo { $shapes } ahora empieza en su punto derecho, en sentido antihorario, como los círculos dibujados: su corte puede empezar en otro punto.
   *[other] Los círculos { $shapes } ahora empiezan en sus puntos derechos, en sentido antihorario, como los círculos dibujados: sus cortes pueden empezar en otro punto.
}
pipeline-explode-dropped = { $count ->
    [one] La forma { $shapes } solo tenía segmentos de menos de { $tolerance } y se ha eliminado.
   *[other] Las formas { $shapes } solo tenían segmentos de menos de { $tolerance } y se han eliminado.
}
pipeline-explode-twins = { $count ->
    [one] La forma { $shapes } estaba dibujada dos veces, encima de otra en su capa, y se ha eliminado.
   *[other] Las formas { $shapes } estaban dibujadas dos veces, encima de otras en sus capas, y se han eliminado.
}
# $label is an operation's label.
pipeline-explode-selects = { $label } ahora selecciona las formas { $shapes }.
pipeline-explode-no-dxf = el proyecto no tiene ningún DXF que descomponer
pipeline-explode-which-dxf = el proyecto tiene { $count } DXF ({ $dxfs }): indica cuál descomponer
pipeline-image-exploded = Imagen { $id } "{ $name }" descompuesta en { $count } { $count ->
    [one] forma dibujada
   *[other] formas dibujadas
}. La imagen ya no está en el proyecto: no se puede volver a vectorizar.
pipeline-text-exploded = Texto { $id } { $name } descompuesto en { $count } { $count ->
    [one] forma dibujada
   *[other] formas dibujadas
}. Sus palabras ya no se pueden editar.
pipeline-explode-no-image = el proyecto no tiene ninguna imagen que descomponer
pipeline-explode-background = la imagen { $id } es un fondo, sin vectorizar: no tiene formas que descomponer
pipeline-explode-which-image = el proyecto tiene { $count } imágenes ({ $images }): indica cuál descomponer
pipeline-explode-no-text = el proyecto no tiene ningún texto que descomponer
pipeline-explode-which-text = el proyecto tiene { $count } textos ({ $texts }): indica cuál descomponer
pipeline-join-gap-range = La separación debe estar entre { $least } y { $most }, es { $got }.
pipeline-join-imported = La forma S{ $id } viene de un DXF: descompón primero el DXF.
pipeline-join-none = No se unió ningún extremo (separación { $gap }).
pipeline-joined = { $pieces } formas unidas en { $count }, { $closed } de ellas cerradas; mayor separación cerrada { $widest }.
pipeline-joined-touching = { $pieces } formas unidas en { $count }, { $closed } de ellas cerradas; sus extremos se tocaban.
pipeline-join-open = { $count } { $count ->
    [one] extremo queda abierto
   *[other] extremos quedan abiertos
}.
# $at a point, $nearest a length.
pipeline-join-open-end = El extremo en { $at }: el otro extremo más cercano está a { $nearest }.
pipeline-join-open-alone = El extremo en { $at }: no hay otro extremo en su capa.
pipeline-join-branch = Tres o más extremos se encuentran en { $at }: ahí no se unen.
pipeline-join-converted = { $count ->
    [one] El spline { $ids } entró como las líneas y arcos con los que se corta.
   *[other] Los splines { $ids } entraron como las líneas y arcos con los que se cortan.
}
pipeline-join-curve-moved = La curva se movió hasta { $moved } cerca de las uniones: un solo spline por los mismos puntos es suave donde se encontraban. Ctrl+Z lo deshace.
pipeline-edit-imported = S{ $id } viene de un DXF, una imagen o un texto: descomponga el DXF, o dibuje la forma, para cambiarla
pipeline-offset-distance = el desfase debe ser mayor que 0, se recibió { $got }
pipeline-offset-vanishes = no queda nada de S{ $id } a { $distance } hacia dentro
pipeline-offset-side = S{ $id } está { $closed ->
    [closed] cerrada: desfásela por fuera o por dentro
   *[open] abierta: desfásela a la izquierda o a la derecha
}
pipeline-offset-failed = S{ $id } no se pudo desfasar: { $why }
pipeline-new-shapes-cut = { $count ->
    [one] La forma nueva está
   *[other] Las { $count } formas nuevas están
} en la capa { $layer }, que { $ops ->
    [one] corta la operación { $operations }
   *[other] cortan las operaciones { $operations }
}.
pipeline-corner-none = S{ $id } no tiene esquinas que redondear o achaflanar
pipeline-corner-not = la esquina { $corner } de S{ $id } no está entre dos lados rectos
pipeline-corner-straight = S{ $id } sigue recta en { $corner }: no hay esquina
pipeline-corner-too-large = es demasiado grande para los lados de S{ $id }: como mucho { $most }
pipeline-cove-too-large = esa mediacaña es demasiado grande para los lados de S{ $id }: como mucho { $most } de profundidad
pipeline-cove-beside-arc = la esquina { $corner } de S{ $id } está junto a un arco: una mediacaña necesita dos lados rectos
pipeline-corner-size = el radio o la distancia debe ser mayor que 0
pipeline-between-same = elige dos formas distintas que unir
pipeline-between-kind = S{ $id } no es una polilínea, línea o arco dibujado abierto: solo esos se unen a otra forma con un redondeo o chaflán
pipeline-between-cove = una mediacaña (un radio negativo) se hace en una esquina de una forma: entre dos formas, indique un radio de 0 o más
pipeline-between-none = ningún redondeo de { $radius } cabe entre S{ $a } y S{ $b } en las partes que se conservan
pipeline-between-too-large = ningún redondeo de { $radius } cabe entre S{ $a } y S{ $b } en las partes que se conservan: como mucho { $most }
pipeline-between-chamfer-large = un chaflán de { $distance } necesita más de S{ $a } o S{ $b } de lo que tienen las partes conservadas
pipeline-between-parallel = S{ $a } y S{ $b } son paralelas donde se eligieron: no hay esquina entre ellas
pipeline-between-middle = el redondeo necesitaría más largo un lado intermedio de S{ $id }; solo se alarga un lado del extremo
pipeline-between-turn = el arco de S{ $id } tendría que crecer una vuelta entera
pipeline-between-chamfer-arc = un chaflán entre formas une dos líneas, y el lado elegido en S{ $id } es un arco
pipeline-between-keep = indica --keep dos veces: un punto cerca de la parte de cada forma que se conserva
pipeline-trim-nothing-crosses = nada cruza S{ $id } ahí (una forma cerrada necesita dos cruces): bórrela en su lugar
pipeline-trim-everything = recortar S{ $id } ahí no dejaría nada: bórrela en su lugar
pipeline-extend-not-straight = solo un extremo recto de S{ $id } se puede alargar
pipeline-extend-nothing-ahead = no hay nada delante de ese extremo de S{ $id }
pipeline-extend-closed = S{ $id } está cerrada: no tiene extremo que alargar
pipeline-break-at-end = ese es un extremo de S{ $id }: no hay nada que partir
pipeline-segment-not-polyline = S{ $id } no es una polilínea: conviértala primero (clic derecho, Convertir en polilínea)
pipeline-segment-none = S{ $id } tiene { $count } segmentos, no el segmento { $segment }
pipeline-segment-only = S{ $id } tiene un solo segmento: borre la forma en su lugar
pipeline-segment-new-piece = S{ $new } es la nueva pieza de S{ $id }: añádala a las operaciones que nombran S{ $id } para que también se corte
pipeline-combine-two = para combinar hacen falta dos formas o más
pipeline-combine-open = S{ $id } está abierta: solo se pueden combinar formas cerradas
pipeline-combine-empty = { $op ->
    [subtract] no queda nada de S{ $id }: las otras formas la cubren por completo
   *[other] las formas no tienen ninguna parte en común: no queda nada
}
pipeline-combine-failed = no se pudieron combinar las formas: { $why }
pipeline-array-count = una matriz tiene de 2 a { $most } formas contando el original, es { $got }
pipeline-array-spacing = las copias quedarían unas sobre otras: da una separación distinta de 0 donde haya más de una columna o fila
pipeline-array-angle = el ángulo debe ser mayor que 0 y de 360 grados como mucho, es { $got }
pipeline-align-two = para alinear hacen falta dos formas o más, o el material en bruto como referencia
pipeline-distribute-three = para distribuir hacen falta tres formas o más
pipeline-shape-gone = S{ $id } ya no existe: { $ops ->
    [one] la operación { $operations } la usaba; vuelve a elegir su geometría
   *[other] las operaciones { $operations } la usaban; vuelve a elegir su geometría
}.

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = no hay nada que exportar: ahí no se muestra ninguna forma
pipeline-export-no-layer = el dibujo no tiene la capa { $layer }
pipeline-export-unverified = no se escribió el DXF: S{ $id } no se volvió a leer igual ({ $why })
pipeline-export-summary = { $count ->
    [one] 1 entidad
   *[other] { $count } entidades
} en { $layers ->
    [one] 1 capa
   *[other] { $layers } capas
}, en { $units ->
    [inch] pulgadas
   *[mm] mm
}.
pipeline-export-renamed = La capa { $from } se llama { $to } en el DXF: un nombre de capa DXF no admite algunos de sus caracteres.

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = un marco tiene como máximo { $most } bordes, se recibió { $got }
pipeline-frame-gap = la separación entre bordes debe ser mayor que 0, se recibió { $got }
pipeline-frame-margin = el margen debe ser 0 o más, se recibió { $got }
pipeline-frame-nothing = no hay nada que enmarcar: ninguna de esas formas está en el dibujo
pipeline-frame-size = el ancho y el alto de un marco deben ser mayores que 0
pipeline-frame-r = el tamaño de las esquinas de este marco es como máximo { $largest }
pipeline-frame-no-fit = ningún marco de este tipo cabe alrededor de esas formas
pipeline-frame-borders-fit = { $count ->
    [one] un borde a { $gap } hacia dentro no cabe en este marco
   *[other] { $count } bordes separados { $gap } no caben en este marco
}
pipeline-frame-border-width = el ancho de ranura de un borde debe ser 0 o más, es { $got }
pipeline-frame-double-width = un borde doble necesita su ancho de ranura: sus dos líneas quedan al doble de esa distancia
pipeline-frame-border-corners = solo los bordes de un marco rectangular pueden tener esquinas propias
pipeline-frame-edited = El marco S{ $id } se cambió a mano, así que ya no sigue lo que rodea.
pipeline-frame-lost = El marco S{ $id } perdió su forma S{ $shape }, así que ya no sigue lo que rodea.
pipeline-frame-follows-nothing = Lo que rodeaba el marco S{ $id } ya no está; se queda donde está y no sigue nada.
pipeline-frame-follows-not = El marco S{ $id } no se puede volver a dibujar alrededor de lo que rodea ({ $why }); se queda como estaba y no sigue nada.
pipeline-frame-not-live = la forma { $id } no es parte de un marco que siga lo que rodea
pipeline-frame-size-follows = el marco S{ $id } toma su tamaño de lo que rodea: cambie su margen en su lugar
pipeline-library-converted = Tu biblioteca se actualizó: los valores de los materiales están ahora en los datos de corte de las herramientas (los archivos antiguos se guardan como .bak).

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = Contorneado { $number }
pipeline-name-pocket = Cajera { $number }
pipeline-name-vcarve = Tallado en V { $number }
pipeline-name-path = Seguir trayectoria { $number }
pipeline-name-chamfer = Chaflán { $number }
pipeline-name-flute = Acanalado { $number }
pipeline-name-pattern = Patrón { $number }
pipeline-name-prism = Prisma { $number }
pipeline-name-moulding = Moldura { $number }
pipeline-name-holes = Taladros { $number }
pipeline-name-surface = Planeado { $number }
pipeline-name-relief = Relieve { $number }
pipeline-name-inlay-pocket = Cajeado de incrustación
pipeline-name-inlay-plug = Tapón de incrustación
pipeline-name-sign-letters = Letras
pipeline-name-sign-carving = Tallado
pipeline-name-sign-background = Fondo
pipeline-name-sign-borders = Bordes
pipeline-name-sign-edge = Chaflán del canto
pipeline-name-sign-cut-out = Recorte
pipeline-name-sign = Letrero
pipeline-sign-raised-imported = todavía no se puede hacer un letrero en relieve alrededor de las formas de una imagen o de un DXF: su vaciado de fondo las necesita en el grupo del letrero, que solo admite formas dibujadas y textos
pipeline-sign-round-oval = las palabras en círculo van con el marco redondo, con palabras nuevas: elija el marco ovalado
pipeline-sign-size = el tamaño de un letrero debe ser mayor que 0 en ambos sentidos, es { $width } × { $height }
pipeline-sign-size-small = el texto no cabe en un letrero de { $width } × { $height }, ni siquiera de 1 mm de alto: hágalo más grande o quite bordes o margen
pipeline-sign-round-size = el texto en redondo necesita un marco redondo: dé el mismo ancho y alto
pipeline-sign-single-line-style = una fuente de un solo trazo se graba a lo largo de sus trazos: elija el estilo grabado, o una fuente de contorno para un letrero en relieve o con incrustación
pipeline-sign-engrave-depth = la profundidad de grabado debe ser mayor que 0, es { $got }
pipeline-sign-list-empty = la lista no tiene letreros: un letrero por línea
pipeline-sign-list-long = la lista tiene { $count } letreros; como mucho { $most } a la vez
pipeline-sign-list-gap = la separación entre letreros debe ser 0 o más, es { $got }
pipeline-sign-list-inlay = una lista de letreros se graba o se hace en relieve; los letreros con incrustación se hacen de uno en uno, cada tapón en un tablero propio
pipeline-sign-list-board = { $count } letreros necesitan un tablero de { $width } × { $height }: ajuste el tablero a los letreros o hágalo más grande
pipeline-sign-list-layer-letters = { $name } letras
pipeline-sign-list-layer-borders = { $name } bordes
pipeline-sign-list-layer-outline = { $name } contorno
pipeline-sign-words = un letrero necesita algunas palabras
pipeline-sign-vbit = la herramienta { $tool } no es una fresa en V con su ángulo: las letras y ranuras de un letrero se cortan con una
pipeline-sign-end-mill = la herramienta { $tool } no es una fresa plana: un letrero se recorta con una
pipeline-sign-border-width = los bordes de un letrero necesitan su ancho de ranura, más de 0, es { $got }
pipeline-sign-raised-border = un letrero en relieve necesita un borde: el fondo se vacía dentro del más interior
pipeline-sign-relief = la profundidad del fondo debe ser más de 0, es { $got }
pipeline-sign-edge = el ancho del chaflán del canto debe ser más de 0, es { $got }
pipeline-sign-board = el grosor del tablero debe ser más de 0 y su margen 0 o más
pipeline-sign-groove-wide = una ranura de { $width } es más ancha de lo que la fresa en V { $tool } puede cortar
pipeline-sign-edge-wide = un chaflán de { $width } es más de lo que la fresa en V { $tool } puede cortar: { $widest } como mucho
pipeline-setup-inlay-plug = Tablero del tapón
pipeline-inlay-vbit = una incrustación se talla en V: la herramienta { $tool } debe ser una fresa en V con ángulo
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name } (agujeros)
pipeline-name-outline-of = { $name } (contorno exterior)
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } y { $outline } seleccionan sus formas una a una: las formas añadidas más tarde al dibujo no las cortan
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = el estilo «{ $style }» corta con «{ $tool }», que no está en tu biblioteca: elige otra herramienta para el estilo
pipeline-style-tool-unknown = el estilo nombra la herramienta { $tool }, que no está en tu biblioteca ni entre sus propias herramientas

pipeline-no-model = no hay modelo { $id } en el proyecto
pipeline-model-unreadable = el modelo no se puede leer
pipeline-model-unreadable-data = el archivo del modelo { $id } no se puede leer del proyecto: { $error }
pipeline-model-no-width = el modelo { $id } no tiene anchura con este eje hacia arriba: elige otro eje
pipeline-model-nothing-kept = no queda nada del modelo { $id } por encima de su nivel de corte: conserva más
pipeline-model-no-outline = el contorno del modelo no se puede dibujar
pipeline-model-read-binary = Modelo { $id }: { $count } triángulos (STL binario), { $x } × { $y } × { $z } leído en { $units }
pipeline-model-read-picture = Modelo { $id }: una imagen de { $width } × { $height } píxeles, leída como mapa de profundidad (blanco arriba)
pipeline-model-read-inflated = Modelo { $id }: una imagen de { $width } × { $height } píxeles, sus formas infladas
pipeline-model-not-picture = los ajustes de mapa de profundidad son para una imagen, y este archivo es un STL
pipeline-model-read-text = Modelo { $id }: { $count } triángulos (STL de texto), { $x } × { $y } × { $z } leído en { $units }
pipeline-model-dropped = se omitieron { $count } triángulos sin área
pipeline-model-open = la superficie tiene { $count } aristas abiertas: la herramienta cae por cada hueco hasta el fondo del relieve
pipeline-model-large = el modelo tiene { $bytes } bytes y se guarda en el proyecto: el proyecto crece otro tanto
pipeline-model-placed = Modelo { $id } en el tablero: { $x } × { $y }, { $z } de profundidad; contorno en { $outlines } formas

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = la herramienta { $tool } no es una fresa de bola ni una fresa plana con radio de esquina: un relieve se acaba con una de ellas
pipeline-relief-needs-end-mill = un fondo o un recorte necesita una fresa plana: indica una, o una de desbaste
pipeline-relief-end-mill = la herramienta { $tool } no es una fresa plana: el fondo o el recorte se corta con una
pipeline-relief-margin = el margen del fondo debe ser mayor que 0 y el radio de las esquinas no menor que 0, se obtuvo { $margin }
pipeline-relief-sink = la profundidad inicial del relieve bajo la superficie del tablero debe ser 0 o más, se obtuvo { $got }
pipeline-relief-nothing = nada de lo que hacer el relieve
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = estilo «{ $style }» en la capa { $layer }: { $operations }
pipeline-rule-skipped = capa { $layer } omitida para el estilo «{ $style }»: ya la corta una operación
pipeline-rule-failed = estilo «{ $style }» no aplicado en la capa { $layer }: { $reason }
pipeline-rule-unmatched = ninguna regla de capa coincide con las capas { $layers }
pipeline-rule-none = ningún estilo tiene una regla de capa: da primero un patrón de capa a un estilo
pipeline-pieces-zero-off = trozo { $piece }: el cero de pieza queda fuera de su tablero, así que su cero es la esquina inferior izquierda del tablero
pipeline-pieces-empty = el trozo { $piece } no tiene nada que mecanizar
pipeline-pieces-no-such = no hay ningún trozo { $piece }
pipeline-pieces-split = { $label } se divide en una junta del trozo { $piece }: la fresa entra en el corte ahí
pipeline-pieces-board-larger = el trozo { $piece } necesita un tablero de { $x } × { $y }, más grande que los tableros de { $board_x } × { $board_y }
pipeline-pieces-none = la sujeción no se mecaniza en trozos

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = Una sujeción cortada en trozos no se puede anidar: sus trozos no admiten instancias
pipeline-nest-two-sided = Una sujeción a dos caras aún no se puede anidar: las piezas del reverso se colocan según las del anverso y quedarían atrás
pipeline-nest-no-parts = La sujeción no tiene ninguna pieza activa que anidar
pipeline-nest-needs-board = El tablero sigue al dibujo; anidar necesita un tablero de tamaño fijo: indica su tamaño (--board 1220x610)
pipeline-nest-no-room = No queda sitio en el tablero para anidar: un margen de { $margin } no deja nada
pipeline-nest-count = { $part } se corta al menos una vez: desactiva la pieza en su lugar
pipeline-nest-not-verified = El anidado no pasó las comprobaciones, un fallo del anidado, y no se cambió nada: { $reason }
pipeline-nest-surface-travel = El planeado del tablero llega a { $reach } a lo largo de { $axis }, más allá del recorrido de la máquina de { $travel }: reduzca el tablero o desactive el planeado
pipeline-nest-board-fails = El tablero no pasa las comprobaciones antes de colocar ninguna pieza, así que no se anidó nada: { $reason }
pipeline-nest-done = { $placed } de { $count } colocadas, en { $width } × { $height } del tablero de { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = No se encontró un anidado mejor; el tablero queda como estaba.
pipeline-nest-unplaced = { $part }, instancia { $instance } es mayor que un tablero vacío: desactivada
pipeline-nest-all-summary = Todas las sujeciones anidadas de nuevo: { $placed } colocadas, tableros usados: { $boards }
pipeline-nest-all-unchanged = Todas las sujeciones anidadas de nuevo: no se encontró un anidado mejor; los tableros quedan como estaban.
pipeline-nest-all-board = { $board }: { $count } colocadas
pipeline-nest-all-board-made = { $board }, un tablero nuevo: { $count } colocadas
pipeline-nest-all-empty = { $board } está vacío ahora: no se corta nada en él
pipeline-nest-all-none = ninguna sujeción se puede anidar: cada una es un reverso, tiene uno, se corta en piezas o sigue el dibujo
pipeline-nest-overflow = { $count } más en { $board }
pipeline-nest-overflow-made = { $count } más en { $board }, un material en bruto nuevo como el primero
pipeline-nest-board-fixed = El tablero seguía al dibujo; ahora mide { $width } × { $height }, con su esquina en el origen del dibujo
pipeline-nest-travel = El tablero mide { $board } en { $axis } y la máquina recorre { $travel }: solo se usa esa parte

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = cualquier material en bruto
pipeline-part-stock-moved = { $part } se corta de { $stock }: { $board }
pipeline-part-stock-made = { $board } ({ $stock }) creada para { $part }
pipeline-part-stock-nowhere = La pieza { $id } no tiene a qué sujeción de su material ir: no pide ninguno o ya está en una
pipeline-part-wrong-stock = { $part } debe cortarse de { $wants }, pero este material en bruto es { $board }
pipeline-mirror-line = el eje de simetría necesita dos puntos distintos
pipeline-mirror-joined = { $count ->
    [one] 1 mitad se unió
   *[other] { $count } mitades se unieron
} con su imagen reflejada en una forma cerrada
pipeline-layer-empty = una capa necesita un nombre
pipeline-points-already = S{ $id } ya tiene puntos que editar: selecciónela y arrástrelos, o use su formulario

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } no es un spline abierto: solo un spline abierto tiene extremos a los que dar dirección
pipeline-along-nothing = Nada termina en el { $end ->
    [start] primer
   *[end] último
} punto de S{ $id } que seguir: una línea, arco, polilínea o spline tiene que terminar justo ahí
pipeline-along-several = { $count } formas terminan en el { $end ->
    [start] primer
   *[end] último
} punto de S{ $id }: cuál seguir sería adivinar; escriba el ángulo en su lugar
