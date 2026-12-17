# The Browser's Drawing folder: the project's DXFs with their layers, its pictures, texts
# and drawn shapes (crates/chipload-gui/src/app/sources.rs).

# The folder's name: everything that is drawn, a noun.
sources-drawing = Dibujo
sources-drawing-hover = Archivos de dibujo, imágenes, textos y formas dibujadas; clic derecho para añadir uno
sources-add-dxf = Añadir DXF o SVG…
sources-add-dxf-hover = Otra pieza: un DXF o SVG colocado y actualizado por separado
# "File > Import DXF" names a menu item.
sources-add-dxf-disabled-hover = Archivo > Importar DXF o SVG empieza un proyecto a partir de uno
sources-import-image = Importar imagen…
sources-import-image-hover = Vectorizar una imagen en formas, para tallado en V
sources-add-text = Añadir texto
sources-add-text-hover = Escribe un texto y luego haz clic donde empieza
sources-no-shapes = Aún no hay formas.
# The name of drawing files (DXF, SVG) in the file dialog's filter.
sources-dxf-filter = Dibujos (DXF, SVG)

# Rows of the folder. $file: the picture's file name; $text: what the text says.
sources-image-title = { $file } (imagen { $id })
sources-text-title = { $text } (texto { $id })
# Rows for the shapes drawn in the app, by kind.
sources-rectangles = Rectángulos
sources-circles = Círculos
sources-polylines = Polilíneas
sources-other-paths = Otros trayectos

sources-dxf-hover = Un clic selecciona todo el archivo: una operación creada a partir de él sigue sus actualizaciones. Su posición y escala se muestran en Propiedades; clic derecho para más
sources-image-hover = Un clic selecciona toda la imagen: una operación creada a partir de ella sigue su revectorizado. Su tamaño y posición se muestran en Propiedades; doble clic para sus ajustes de vectorizado
sources-text-hover = Un clic selecciona todo el texto: una operación creada a partir de él sigue sus cambios. Lo que dice, su fuente, tamaño y posición están en Propiedades
sources-drawn-hover = Un clic selecciona estas formas; Ctrl+clic las añade
sources-layer-hover = Un clic selecciona esta capa de este archivo: una operación creada a partir de ella solo corta esta capa de este archivo

# Right-click menu items, verbs.
sources-select = Seleccionar
sources-show = Mostrar
sources-hide = Ocultar
sources-show-only-layer = Mostrar solo esta capa
sources-show-all-layers = Mostrar todas las capas
sources-show-only-layer-hover = Solo se muestran las capas con este nombre, en cada DXF, imagen, texto y tipo de forma dibujada (Alt+clic en el ojo). Otra vez: se muestran todas las capas. Las formas ocultas se mecanizan igualmente.
sources-place = Colocar…
sources-place-hover = Mover, girar o escalar este archivo de dibujo, en sus propiedades
sources-update-from-dxf = Actualizar desde un DXF o SVG…
sources-update-from-path = Actualizar desde una ruta…
sources-remove-dxf-hover = Quitar este archivo de dibujo y sus formas
sources-trace-settings = Ajustes de vectorizado…
sources-trace-settings-hover = Umbral, suavizado, contornos o líneas centrales; su tamaño y posición están en sus propiedades
sources-remove-image-hover = Quitar la imagen y sus formas
sources-remove-text-hover = Quitar el texto y sus letras

# Followed by the project's problems, one per line.
sources-project-incomplete = El proyecto no está completo:
# Followed by the error on its own line.
sources-remove-dxf-failed = No se pudo quitar el archivo de dibujo:
sources-explode = Descomponer en formas…
sources-explode-hover = Convertir las formas de este archivo en formas dibujadas que puedes editar; se pierde el vínculo con el archivo
sources-explode-image-hover = Convertir las formas vectorizadas en formas dibujadas que puedes editar; la imagen desaparece
sources-explode-text-hover = Convertir las letras en formas dibujadas que puedes editar; las palabras ya no se podrán editar
sources-explode-failed = No se pudo descomponer el archivo de dibujo:
sources-join-failed = No se pudieron unir las formas:
sources-drawn-layer-hover = Haz clic para seleccionar estas formas; el ojo las oculta
sources-shape-hover = Haz clic para seleccionarla; Ctrl+clic añade o quita; clic derecho para renombrar, copiar o eliminar
sources-rename = Renombrar…
sources-copy-shape = Copiar
sources-delete-shape = Eliminar
sources-polygons = Polígonos
sources-splines = Splines
sources-ellipses = Elipses

sources-contour-row = n.º { $id }  { $state }
sources-contour-state = { $state ->
    [hole] agujero
    [open] abierto
    [invalid] no válido
    [construction] auxiliar
   *[outer] exterior
}
sources-contour-size = { $width } × { $height }
sources-contour-hover = Un clic selecciona solo este contorno y lo muestra en el lienzo; Ctrl+clic lo añade o lo quita, como en el lienzo
sources-select-layer = Seleccionar capa
