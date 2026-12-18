# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = Pfad S{ $id }
shape-form-title-circle = Kreis S{ $id }
shape-form-title-rectangle = Rechteck S{ $id }
shape-form-title-polyline = Polylinie S{ $id }

# The drawing layer the shape is on.
shape-form-layer = Layer
shape-form-radius = Radius
shape-form-length = Länge (X)
shape-form-width = Breite (Y)
shape-form-angle = Winkel
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = Geschlossen
shape-form-closed-checkbox = zurück zum ersten Punkt
shape-form-start-direction = Startrichtung
shape-form-end-direction = Endrichtung
shape-form-direction-automatic = automatisch
shape-form-direction-set = Festlegen
shape-form-direction-set-hover = Diesem Ende eine eigene Richtung geben, ausgehend von der jetzigen (Grad, 0 = +X, gegen den Uhrzeigersinn)
shape-form-direction-auto = Auto
shape-form-direction-auto-hover = Zurück zur Richtung, die sein Endstück ergibt
shape-form-direction-along = Entlang des Anschlusses
shape-form-direction-along-hover = Die Linie, den Bogen, die Polylinie oder den Spline, der an diesem Punkt endet, ohne Knick fortsetzen
shape-form-directions-dropped = Geschlossen hat der Spline keine Enden: seine Endrichtungen sind entfernt
# Del is the keyboard key.
shape-form-delete = Form löschen  (Del)
shape-form-delete-hover = Bearbeitungen, die sie verwenden, werden markiert, bis ihre Geometrie neu gewählt ist

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = Auf der Zeichenfläche: ein Quadrat ziehen verschiebt einen Punkt (Shift: 15°-Schritte) · Strg+Klick auf Quadrate wählt mehrere, eines ziehen verschiebt sie zusammen · eine Linie (oder ihren runden Mittelgriff) ziehen verschiebt dieses Segment · Strg+Ziehen fügt dort einen neuen Punkt ein · Shift+Ziehen biegt das Segment zu einem Bogen (Wölbung) · der gestrichelte Rahmen verschiebt, dreht und skaliert sie · Alt: ohne Fang

shape-form-corner-radius = Eckenradius
shape-form-corner-radius-hover = Rundet alle vier Ecken; höchstens die Hälfte der kürzeren Seite. Negativ: Hohlkehlen, jede Ecke von einem Bogen um sie herausgeschnitten
# A button that sets the corner radius back to 0.
shape-form-reset = Zurücksetzen
shape-form-sharp-corners = Scharfe Ecken
# The centre point of a circle or rectangle.
shape-form-centre = Mittelpunkt

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = Wölbung
shape-form-bulge-hover = Biegung des Segments zum nächsten Punkt: 0 gerade, 1 ein Halbkreis (gegen den Uhrzeigersinn), -1 andersherum
shape-form-insert-point = Nach diesem einen Punkt einfügen
shape-form-delete-point = Diesen Punkt löschen

# An imported shape (from a DXF) can't be edited.
shape-form-imported = Form S{ $id } (importiert, schreibgeschützt)
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = Layer { $layer }, { $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = Element
shape-form-position = Position
shape-form-position-hover = Der gewählte Punkt des Rahmens darum (zu Beginn die linke untere Ecke); ein eingegebener Wert verschiebt ihn dorthin
shape-form-relative = Relativ
shape-form-relative-hover = Aktiviert: die eingegebenen Zahlen verschieben die Auswahl um so viel. Deaktiviert: sie setzen den gewählten Punkt ihres Rahmens
shape-form-anchor-hover = Einen Punkt des Rahmens um die Auswahl anklicken: eine Ecke, die Mitte einer Seite oder die Mitte. X und Y gelten für diesen Punkt
shape-form-size = Größe
shape-form-size-hover = Breite und Höhe des Rahmens darum; ein eingegebener Wert skaliert um die Mitte des Rahmens
shape-form-keep-proportions = Proportionen beibehalten
shape-form-keep-proportions-hover = Angehakt: eine neue Breite oder Höhe skaliert gleichmäßig. Nicht angehakt: es streckt nur in eine Richtung; Kreise werden dann zu Ellipsen, Bögen zu Polylinien, die der gestreckten Kurve folgen, und Eckradien bleiben
shape-form-keep-sides-hover = Aktiviert: eine neue Länge ändert die Breite im gleichen Verhältnis, eine neue Breite die Länge
shape-form-turn = Drehen
shape-form-turn-ccw-hover = Eine Vierteldrehung gegen den Uhrzeigersinn um die Mitte des Rahmens
shape-form-turn-cw-hover = Eine Vierteldrehung im Uhrzeigersinn um die Mitte des Rahmens
shape-form-turn-by = um{" "}
shape-form-turn-by-hover = Winkel eingeben und Enter drücken, um sie um so viel zu drehen (gegen den Uhrzeigersinn; negativ im Uhrzeigersinn)
shape-form-name = Name
shape-form-name-hover = Ihr Name im Browser; leer: nach ihrer Nummer angezeigt
shape-form-title-slot = Langloch S{ $id }
shape-form-title-polygon = Vieleck S{ $id }
shape-form-sides = Seiten
shape-form-polygon-radius = Radius
shape-form-polygon-radius-hover = Vom Mittelpunkt zu einer Ecke
shape-form-across-flats = Schlüsselweite
shape-form-across-flats-hover = Von einer Seite zur gegenüberliegenden (doppelter Abstand vom Mittelpunkt zur Seitenmitte); ändert den Radius
shape-form-title-star = Stern S{ $id }
shape-form-star = Stern
shape-form-star-checkbox = Innenecken zwischen den Spitzen
shape-form-star-hover = Ein Stern: eine Innenecke zwischen je zwei Spitzen. Abgewählt ein regelmäßiges Vieleck mit denselben Spitzen
shape-form-points = Spitzen
shape-form-inner = Innenradius
shape-form-inner-hover = Wie weit die Ecken zwischen den Spitzen vom Mittelpunkt entfernt sind; kleiner als der Radius
shape-form-ratio = Verhältnis
shape-form-ratio-hover = Der Innenradius als Anteil des Radius: 0,382 der klassische fünfzackige Stern. Eine Änderung des Radius behält es bei
shape-form-polygon-angle = Winkel
shape-form-polygon-angle-hover = Wohin die erste Ecke zeigt, gegen den Uhrzeigersinn von +X
shape-form-title-spline = Spline S{ $id }
shape-form-title-ellipse = Ellipse S{ $id }
shape-form-corner-radius-column = Radius
shape-form-corner-radius-column-hover = Ein Radius an einer Ecke rundet sie mit einem Bogen, der beide Seiten berührt; der Punkt bleibt an der spitzen Ecke. 0: spitz. Negativ: eine Hohlkehle, die Ecke von einem Bogen dieser Größe um sie herausgeschnitten (zwischen geraden Seiten)
shape-form-corner-radius-none = Keine Ecke zum Runden: die Seiten gehen glatt ineinander über oder laufen gerade weiter oder zurück
shape-form-corners = Ecken
shape-form-each-corner = Jede Ecke
shape-form-each-corner-hover = An: ein Radius pro Ecke, gegen den Uhrzeigersinn ab der ersten nummeriert (beim Rechteck: ab der unteren linken bei 0°). Aus: ein Radius für alle Ecken
