# The header: the top bar and the ribbon of grouped buttons (crates/chipload-gui/src/app/header.rs).

# Export's hover text. $count is the number of parts that are cut (always more than one),
# $part the name of the part the preview shows.
header-export-hover = Den geprüften G-Code speichern
header-export-hover-parts = Den geprüften G-Code aller gefrästen Teile speichern ({ $count } Teile)
header-export-hover-parts-shown = Den geprüften G-Code aller gefrästen Teile speichern ({ $count } Teile); die Vorschau zeigt nur „{ $part }“
header-export-generating-hover = Den G-Code speichern, sobald er berechnet ist
header-export-first-hover = Zuerst berechnen

# The top bar's icon buttons.
header-open-hover = Ein Projekt öffnen
header-save-hover = Das Projekt speichern
header-undo = Rückgängig
header-redo = Wiederholen
# The colour theme button: what is set now, a click goes on to the next.
header-theme-system-hover = Farbschema: wie im System eingestellt. Klicken für das nächste.
header-theme-light-hover = Farbschema: hell. Klicken für das nächste.
header-theme-dark-hover = Farbschema: dunkel. Klicken für das nächste.

# The tab with the open project's file name.
header-new-project = Neues Projekt
header-tab-unsaved-hover =
    { $path }
    Ungespeicherte Änderungen
header-tab-not-saved-hover = Noch nicht gespeichert

# The ribbon's groups: their captions (shown in capitals) open the menu of the same name.
header-group-file = Datei
header-group-draw = Zeichnen
header-group-operation = Bearbeitung
# FILE: short words under icons.
header-new = Neu
header-new-hover = Ein neues Projekt oder Schild, eine importierte Zeichnung oder ein geöffnetes Projekt: die Auswahl des Startbildschirms
header-open = Öffnen
header-import = Import
header-import-hover = Neues Projekt aus einer DXF oder SVG
header-save = Speichern

# DRAW: short words under icons, and what each does.
header-circle = Kreis
header-circle-hover = Einen Kreis zeichnen: Mittelpunkt, dann ein Punkt darauf
header-rectangle = Rechteck
header-rectangle-hover = Ein Rechteck zeichnen: zwei gegenüberliegende Ecken
header-polyline = Polylinie
header-polyline-hover = Eine Polylinie zeichnen: Punkte anklicken
header-text = Text
header-text-hover = Einen Text schreiben: klicken, wo er beginnt, dann unter Eigenschaften eintippen
header-sign = Schild
header-sign-hover = Neues Schild…: Wörter, ein Rahmen, der Stil und die Werkzeuge in einem Dialog; das Schild wird gezeichnet und jede Operation, die es schneidet, hinzugefügt
header-two-sided = Zweiseitig
header-two-sided-hover = Zweiseitig…: eine Rückseite für das Brett, gewendet, mit Passstiften, die es genau zurücklegen, in einem Dialog
header-image = Bild
header-image-hover = Ein Bild in Formen nachzeichnen, für V-Gravur oder Pfad folgen
header-add-dxf = DXF/SVG
header-add-dxf-hover = Eine DXF oder SVG in dieses Projekt, neben das Vorhandene: eigenständig platziert und aktualisiert
# "FILE > Import": the ribbon group FILE and its Import button.
header-add-dxf-first-hover = Zuerst eine DXF oder SVG importieren (DATEI > Import)
header-model = 3D-Modell
header-model-hover = Ein STL-Modell für ein Relief, in diesem Projekt (oder einem neuen)
# OPERATION: "Follow" is the short word under the icon for a Follow path operation.
header-follow = Pfad
# $operation is what the operation does (a hover text of its own).
header-needs-selection-hover = { $operation }. Zuerst Formen auswählen.
header-select-shapes-first = Zuerst Formen auswählen
header-new-profile = Neu: Konturfräsen
header-new-pocket = Neue Tasche
header-new-vcarve = Neue V-Gravur
header-new-follow-path = Neu: Pfad folgen
header-new-chamfer = Neue Fase
header-new-holes = Neue Bohrungen
header-new-surface = Neu: Planfräsen
header-new-relief = Neues Relief

# LIBRARY
header-machines = Maschinen
header-relief = Relief
header-relief-hover = Ein Relief aus einem 3D-Modell in einem Schritt: gedreht, geschnitten, skaliert, geschruppt, mit Hintergrund oder Ausschnitt
header-tool-library = Werkzeugbibliothek

# VIEW
header-measure = Messen
header-measure-hover = Zwei Klicks ergeben Abstand, ΔX, ΔY und Winkel. Was gezeigt wird, steht in der Leiste der Zeichenfläche.

# Generate and Export at the ribbon's right end.
header-export = Export
header-cancel = Abbrechen
header-cancel-hover = Berechnung stoppen
header-generate = Berechnen
header-generate-hover = Werkzeugwege planen, G-Code schreiben und prüfen
# Generate is greyed out: the project has no operations yet.
header-generate-no-operations = Noch nichts zu berechnen: Formen auswählen, dann eine Bearbeitung hinzufügen (Konturfräsen, Tasche, …)
header-arc = Bogen
header-arc-hover = Einen Bogen zeichnen: Anfang, Ende, dann ein Punkt, durch den er geht
header-slot = Langloch
header-slot-hover = Ein Langloch zeichnen: die Mittelpunkte der Enden, dann die Breite
header-polygon = Vieleck
header-polygon-hover = Ein regelmäßiges Vieleck zeichnen: Mittelpunkt, dann eine Ecke (die Seitenzahl in der Statusleiste)
header-group-modify = Ändern
header-group-wizards = Assistenten
header-offset = Versatz
header-offset-hover = Eine Form im Abstand zu den ausgewählten: auf die Seite fahren, klicken oder den Abstand eingeben
header-fillet = Abrunden
header-fillet-hover = Eine Ecke einer gezeichneten Form mit einem Bogen runden: die Ecke anklicken, ohne die Form vorher auszuwählen (sie wird markiert, wenn der Zeiger nahe ist); Umschalt+Klick rundet jede Ecke. Ein negativer Radius schneidet sie um die Ecke nach innen: eine Hohlkehle
header-chamfer = Fase
header-chamfer-hover = Eine Ecke einer gezeichneten Form gerade abschneiden: die Ecke anklicken, ohne die Form vorher auszuwählen (sie wird markiert, wenn der Zeiger nahe ist); Umschalt+Klick schneidet jede Ecke. Für einen Bogen um die Ecke nach innen: Abrunden mit negativem Radius (eine Hohlkehle)
header-trim = Stutzen
header-trim-hover = Das Stück einer gezeichneten Form unter dem Cursor entfernen, bis dahin, wo andere Formen sie kreuzen: das Stück anklicken
header-extend = Verlängern
header-extend-hover = Das gerade Ende einer offenen gezeichneten Form bis zur nächsten Form verlängern: nahe dem Ende klicken
header-break = Teilen
header-break-hover = Eine gezeichnete Form am geklickten Punkt teilen: eine offene in zwei, eine geschlossene öffnet sich dort
header-union = Vereinigen
header-union-hover = Die gewählten geschlossenen Formen zu einer verbinden: alles, was eine von ihnen bedeckt
header-subtract = Abziehen
header-subtract-hover = Die gewählten geschlossenen Formen aus der Form ausschneiden, die Sie danach klicken
header-intersect = Schneiden
header-intersect-hover = Behalten, was alle gewählten geschlossenen Formen bedecken
header-array = Anordnung
header-array-hover = Kopien der gewählten gezeichneten Formen in einem Raster: Spalten, Reihen und Abstand unter Auswahl
header-polar-array = Kreisanordnung
header-polar-array-hover = Kopien der gewählten gezeichneten Formen um einen Mittelpunkt, den Sie klicken: Anzahl und Winkel unter Auswahl
header-new-flute = Neue Kannelur
header-new-pattern = Neues Muster
header-new-prism = Neues Prisma
header-new-moulding = Neue Profilfräsung
header-rectangle-centre-hover = Ein Rechteck zeichnen: die Mitte, dann eine Ecke
header-ellipse = Ellipse
header-ellipse-hover = Eine Ellipse zeichnen: zwei Ecken des Rahmens, in den sie passt
header-ellipse-centre-hover = Eine Ellipse zeichnen: die Mitte, dann eine Ecke ihres Rahmens
header-rectangle-aligned-hover = Ein Rechteck zeichnen: die beiden Enden einer Kante, dann die Breite
header-variants-hint = Der Pfeil oder ein Rechtsklick: andere Arten, es zu zeichnen
header-circle-two-hover = Einen Kreis zeichnen: die beiden Enden eines Durchmessers
header-circle-three-hover = Einen Kreis zeichnen: drei Punkte darauf
header-arc-centre-hover = Einen Bogen zeichnen: Mittelpunkt, Anfang, dann Ende
header-polygon-side-hover = Ein regelmäßiges Vieleck zeichnen: Mittelpunkt, dann die Mitte einer Seite (Schlüsselweite)
header-polygon-edge-hover = Ein regelmäßiges Vieleck zeichnen: die beiden Enden einer Seite; es liegt links davon
header-spline = Spline
header-spline-hover = Einen Spline zeichnen: die Punkte anklicken, durch die eine glatte Kurve geht
header-mirror = Spiegeln
header-mirror-hover = Die gewählten gezeichneten Formen an einer Achse spiegeln: ihre zwei Punkte anklicken, oder eine gerade Linie wie eine Mittellinie anklicken
header-scale = Skalieren
header-scale-hover = Die Auswahl über eine Länge skalieren: zwei Punkte klicken, dann die Länge eingeben, die ihr Abstand haben soll, oder einen dritten Punkt in diesem Abstand klicken. Der erste Punkt bleibt
header-slot-arc-hover = Ein Bogenlangloch zeichnen: den Mittelpunkt seines Bogens, Anfang und Ende seiner Mittellinie, dann die Breite
