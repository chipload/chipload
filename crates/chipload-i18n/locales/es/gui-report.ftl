# The report panel under the canvas: what the last action had to say, and the drawing's
# facts (crates/chipload-gui/src/app/report.rs).

# The panel's name, a noun.
report-heading = Informe
report-details = Detalles ({ $count })
# The heading of the drawing's facts. An issue is something the import repaired or ignored.
report-drawing-title = Dibujo: { $contours ->
        [one] { $contours } contorno
       *[other] { $contours } contornos
    }, { $issues ->
        [0] sin incidencias
        [one] { $issues } incidencia
       *[other] { $issues } incidencias
    }
report-select-operation-hover = Seleccionar la operación { $number }
# A line of a list in the report, indented under its heading: $line is a message from
# the project (a problem). Only the two spaces in front are this text's.
report-indented = {"  "}{ $line }
report-select-tool-hover = Abrir la herramienta T{ $tool }
report-update-tools-hover = Dar a estas herramientas los valores de tu biblioteca, en un solo paso de deshacer
report-place-dowels = Recolocar los agujeros de pasador
report-place-dowels-hover = Mover los dos círculos a donde van ahora, lejos de los cortes de ambas caras, como un paso de deshacer. No una vez mecanizado el anverso: sus agujeros ya están hechos
report-part = Pieza { $number } · { $name }
report-file = Archivo { $number }
report-select-instance-hover = Seleccionar la instancia #{ $number }
report-show-issue-hover = Mostrarlo en el lienzo
