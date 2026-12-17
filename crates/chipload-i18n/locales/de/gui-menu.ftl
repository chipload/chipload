# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = Sprache
menu-language-system = System
menu-language-review = { $language } (Prüfung erwünscht)
# File menu.
menu-new-project = Neu…
menu-open = Öffnen…
menu-open-recent = Zuletzt geöffnet
# Empties the list of recent projects.
menu-clear-list = Liste leeren
menu-import-dxf = DXF, SVG oder STL importieren…
menu-import-image = Bild importieren…
menu-import-image-hover = Ein Bild in Formen nachzeichnen, für V-Gravur
menu-open-path = Pfad öffnen…
menu-import-image-path = Bild aus Pfad importieren…
menu-several-dxfs = Mehrere Zeichnungsdateien: eine im Browser aktualisieren (Rechtsklick)
menu-add-dxf = DXF oder SVG zum Projekt hinzufügen…
menu-add-dxf-hover = Eine DXF oder SVG in dieses Projekt, neben das Vorhandene: eigenständig platziert und aktualisiert
menu-add-dxf-path = DXF oder SVG aus Pfad hinzufügen…
menu-save = Speichern
menu-save-as = Speichern unter…
menu-save-path = In Pfad speichern…
menu-export = G-Code exportieren
menu-export-as = G-Code exportieren unter…
menu-export-all = Alle Aufspannungen exportieren…
menu-export-all-hover = G-Code und Einrichteblatt jeder Aufspannung auf einmal, benannt -S1, -S2 …; nichts wird geschrieben, solange nicht jede Aufspannung berechnet ist
menu-export-path = G-Code in Pfad exportieren…
menu-export-dxf = Zeichnung als DXF exportieren…
menu-export-dxf-hover = Die Formen, die die Zeichenfläche zeigt, auf ihren Layern, für einen Laser, ein CAD-Programm oder ein Angebot
menu-construction = Hilfsgeometrie
menu-construction-hover = Hilfsgeometrie: gepunktet gezeigt und zum Fangen da, aber nie gefräst. Für Hilfslinien und -kreise beim Zeichnen
menu-toggle-construction = Hilfsgeometrie ein oder aus
menu-quit = Beenden

# Edit: undo, and the selected drawn shapes.
menu-undo = Rückgängig
menu-redo = Wiederholen
menu-only-drawn = Nur gezeichnete Formen; importierte ändern sich nur mit ihrer Datei
menu-copy = Kopieren
menu-paste = Einfügen
menu-mirror-left-right = Links–rechts spiegeln
menu-mirror-up-down = Oben–unten spiegeln
menu-mirror-hover = Die ausgewählten gezeichneten Formen um die Mitte ihres Rahmens spiegeln
menu-delete-shapes = Löschen
menu-delete-shapes-hover = Löscht die Auswahl: gezeichnete Formen, oder einen Text, ein Bild oder eine DXF als Ganzes; eine einzelne Form aus einer importierten Zeichnung ändert sich nur mit ihrer Datei
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = Als Selektor kopieren

# Job menu.
menu-cancel-generation = Berechnung abbrechen
menu-generate = Berechnen

# View menu.
menu-fit-view = Ansicht einpassen
menu-top-view = Draufsicht
menu-measure = Messen
menu-measure-hover = Zwei Klicks ergeben Abstand, ΔX, ΔY und Winkel
menu-3d-view = 3D-Ansicht
menu-z-scale = Z-Maßstab in 3D
menu-reverse-orbit = Links-rechts-Drehen in 3D umkehren
menu-reverse-orbit-hover = Ein Ziehen nach links oder rechts bewegt die Ansicht um das Modell, wie früher in Chipload, statt das Modell mit der Maus zu drehen
menu-sim-detail = Detailgrad der Simulation
menu-sim-detail-normal = Normal
menu-sim-detail-fine = Fein
menu-sim-detail-hover = Fein: kleinere Zellen, bis zu 16 Millionen, daher dauert die Simulation bis zu zehnmal so lange. In 3D hineinzoomen, um die Details zu sehen.
menu-show-grid = Raster zeigen
menu-snap = Am Raster und an Formen fangen
menu-show-grid-hover = Linien auf dem Fangraster, jede zehnte kräftiger
menu-show-rulers = Lineale zeigen
menu-show-rulers-hover = Lineale am oberen und linken Rand der Zeichenfläche in der Draufsicht: Zeichnungskoordinaten, der Mauszeiger markiert
menu-show-turn-axis = Wendeachse zeigen
menu-show-turn-axis-hover = Die Linie, um die ein zweiseitiges Brett gewendet wird, gestrichelt über das Brett
menu-show-legend = Legende zeigen
menu-fold-panels = Bereiche ausblenden
menu-open-panels = Bereiche einblenden
menu-panels-hover = Größte Zeichenfläche: alle Bereiche ausgeblendet, und wieder wie zuvor
menu-panels = Bereiche
menu-reset-layout = Anordnung zurücksetzen
menu-reset-layout-hover = Die Bereiche wieder am Anfang: der Browser links, Eigenschaften und Formen rechts, der Bericht unten
menu-auto-update = Werkzeugweg automatisch aktualisieren
menu-auto-update-hover = Eine halbe Sekunde nach jeder Änderung selbst berechnen
menu-show-toolpath = Werkzeugweg zeigen
menu-show-toolpath-hover = Werkzeugweg ausblenden, um die Zeichnung oder das simulierte Rohteil zu sehen
menu-show-drawing = Zeichnung zeigen
menu-show-drawing-hover = Zeichnung ausblenden, um nur das Rohteil oder den Werkzeugweg zu sehen
menu-show-images = Bilder zeigen
menu-show-images-hover = Die in Formen nachgezeichneten Bilder, blass über dem Rohteil
# The stock: the material being cut, as the simulation shows it.
menu-simulate = Simulieren
menu-simulation-hint = Das Rohteil zeigen, wie das Programm es hinterlässt: jede Bewegung mit der Form des Werkzeugs gefräst (dunkler ist tiefer; rot ist unterhalb des Rohteils). Nur Anzeige.
# The unit's name, as a choice next to "mm".
menu-units-inch = Zoll
# Draw menu.
menu-draw-circle = Kreis
menu-draw-rectangle = Rechteck
menu-draw-ellipse = Ellipse
menu-draw-polyline = Polylinie
menu-draw-text = Text
menu-draw-text-hover = Einen Text schreiben, dann klicken, wo er beginnt
menu-draw-frame = Rahmen…
menu-draw-frame-hover = Ein Rahmen für ein Schild: um die Auswahl oder in einer Größe, mit Randlinien
menu-frame-selection = Rahmen um die Auswahl…
menu-frame-selection-hover = Ein Rahmen um die ausgewählten Formen, nur gezeichnet: keine Operationen. ASSISTENTEN > Schild macht ein ganzes Schild
menu-wizard-sign = Neues Schild…
menu-wizard-sign-hover = Ein ganzes Schild in einem Schritt: die Wörter, ein Rahmen, der ihnen folgt, und jede Operation, die es schneidet
menu-wizard-two-sided = Zweiseitig…
menu-wizard-two-sided-hover = Eine Rückseite für das Brett mit ihren Passstiften in einem Schritt, oder die vorhandene Rückseite geändert
menu-wizard-relief = Relief…

# Help menu.
menu-user-guide = Benutzerhandbuch
menu-shortcuts = Tastenkürzel
menu-about = Über und Lizenzen

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = Teil { $part } von { $count }
menu-status-all-parts = alle Teile
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = Zeit { $time }
menu-status-time-hover = Geschätzte Bearbeitungszeit (Details im Bericht)
menu-status-active-part = aktives Teil: { $name }
menu-status-active-part-hover = Neue Bearbeitungen kommen in das aktive Teil (Browser, Rechtsklick auf ein Teil)
menu-status-units-hover = Längen werden in diesen Einheiten gezeigt (Ansicht > Einheiten)
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = Raster { $step }
menu-status-grid-hover = Die Rasterweite: Klicks beim Zeichnen rasten darauf ein (G blendet es aus)
menu-status-post-hover = Der Postprozessor (Maschine)
# Pieces in all, from every part that is cut.
menu-status-pieces = { $count ->
    [one] { $count } Stück
   *[other] { $count } Stück
}
menu-status-copies = { $count ->
    [one] einmal gefräst
   *[other] { $count }-mal gefräst
}
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = (Werkstück X { $x }  Y { $y })
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — gefangen an { $target }
menu-generating = Berechnung läuft…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = Ziehen nach ({ $x }, { $y }){ $snapped } (Alt: ohne Fang; Shift: 15°-Schritte; an einem Segment fügt Strg einen Punkt ein, Shift biegt es)
menu-dragging-instance = Instanz wird verschoben (Shift: 15°-Schritte; Esc setzt sie zurück)
menu-status-hint = [Leertaste+Ziehen] verschiebt die Ansicht · [Klick] wählt eine Zeichnung, ein Bild, einen Text oder eine Gruppe ganz · [Doppelklick] eine Kontur · [Ctrl+Klick] fügt hinzu oder lässt aus · [Esc] hebt auf
menu-status-simulate-hint = Simulieren: [ziehen] verschiebt (3D: dreht) · Nummer eines Arbeitsgangs anklicken öffnet ihn · [F6] zurück zu Bearbeiten
menu-join-ends = Enden verbinden…
menu-join-ends-hover = Offene gezeichnete Polylinien, deren Enden sich fast treffen, zu einer verbinden: die ausgewählten, oder alle, wenn keine ausgewählt ist
menu-join-ends-disabled-hover = Es gibt keine gezeichneten Formen. Die Formen einer DXF lassen sich verbinden, sobald sie aufgelöst ist (Rechtsklick auf sie im Browser).
menu-draw-arc = Bogen
menu-draw-slot = Langloch
menu-draw-polygon = Vieleck
menu-polygon-sides = Seiten
menu-polygon-star = Stern
menu-polygon-star-hover = Einen Stern zeichnen: eine Innenecke zwischen je zwei Spitzen; Seiten ist dann die Zahl der Spitzen
menu-polygon-inner = Innen
menu-polygon-inner-hover = Der Abstand der Innenecken vom Mittelpunkt als Anteil des Radius: 0,382 der klassische fünfzackige Stern, 0,5 ein dicker, 0,2 ein schlanker
menu-modify-offset = Versatz
menu-modify-fillet = Abrunden
menu-modify-chamfer = Fase
menu-modify-trim = Stutzen
menu-modify-extend = Verlängern
menu-modify-break = Teilen
menu-modify-union = Vereinigen
menu-modify-subtract = Abziehen
menu-modify-intersect = Schneiden
menu-modify-array = Anordnung
menu-modify-polar-array = Kreisanordnung

menu-bar-file = Datei
menu-bar-edit = Bearbeiten
menu-bar-view = Ansicht
menu-bar-draw = Zeichnen
menu-bar-modify = Ändern
menu-bar-operation = Bearbeitung
menu-bar-wizards = Assistenten
menu-bar-library = Bibliothek
menu-bar-help = Hilfe
menu-preferences = Einstellungen…
menu-preferences-hover = Einstellungen im Browser, unter der Bibliothek: Einheiten, Sprache, Farbschema, Einrichteblatt, automatisch aktualisieren
menu-draw-spline = Spline
menu-modify-mirror = An einer Achse spiegeln
menu-modify-scale = Über eine Länge skalieren
menu-polyline-radius = Radius
menu-polyline-radius-hover = Jede Ecke der Polylinie, die gezeichnet wird, wird mit diesem Radius gerundet (0: spitz); eine Ecke mit zu kurzen Seiten bekommt das Größte, was passt
menu-polyline-line = Linie
menu-polyline-line-hover = Die nächsten Seiten sind gerade Linien
menu-polyline-arc = Bogen
menu-polyline-arc-hover = Die nächsten Seiten sind Bögen, jeder schließt glatt an die Seite davor an; der Klick legt sein Ende fest

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = Ausschneiden
edit-menu-paste-here-hover = Die kopierten Formen hier zentriert einfügen
edit-menu-layer = Layer
edit-menu-new-layer = Neuer Layer…
edit-menu-new-layer-hover = Namen eingeben und Enter drücken: die gewählten gezeichneten Formen kommen auf diesen Layer
edit-menu-layer-moved = { $count ->
    [one] Die Form liegt jetzt auf Layer „{ $layer }“.
   *[other] { $count } Formen liegen jetzt auf Layer „{ $layer }“.
}
edit-menu-layer-refused = Der Layer kann nicht geändert werden
edit-menu-properties = Eigenschaften
edit-menu-properties-hover = Die Auswahl im Eigenschaften-Bereich zeigen
edit-menu-delete-points = { $count ->
    [one] Punkt löschen
   *[other] { $count } Punkte löschen
}
edit-menu-start-here = Schnitt hier beginnen
edit-menu-start-here-hover = Jede Bearbeitung, die diese Kontur fräst, beginnt an diesem Punkt
edit-menu-start-here-disabled-hover = Keine Bearbeitung mit Startpunkt fräst diese Kontur
edit-menu-delete-segment = Segment löschen
edit-menu-delete-segment-hover = Dieses Segment herausnehmen: am Ende wird die Polylinie kürzer, in der Mitte werden es zwei, eine geschlossene öffnet sich hier
edit-menu-delete-segment-disabled-hover = Rechtsklick auf ein Segment einer Polylinie. Ein Rechteck, Polygon, Kreis oder eine Ellipse braucht zuerst Bearbeitbare Punkte erzeugen
edit-menu-segment-deleted = Segment von S{ $id } gelöscht
edit-menu-segment-split = S{ $id } ist jetzt zwei: S{ $new } ist das neue Stück
edit-menu-points-least = Die Form braucht mindestens { $least } Punkte: nach dem Löschen wären es weniger
edit-menu-points-deleted = { $count ->
    [one] Punkt gelöscht.
   *[other] { $count } Punkte gelöscht.
}
edit-menu-points-refused = Die Punkte können nicht gelöscht werden
edit-menu-started-here = Der Schnitt beginnt jetzt an dem Punkt.
edit-menu-make-points = Bearbeitbare Punkte erzeugen
edit-menu-make-points-hover = Die Form wird eine Polylinie, deren Punkte Sie ziehen, hinzufügen und löschen können; sie behält ihre Nummer, ihre Bearbeitungen schneiden sie weiter
edit-menu-points-made = S{ $id } ist jetzt eine Polylinie: ziehen Sie ihre Punkte oder ändern Sie sie im Formular
edit-menu-points-not-made = Bearbeitbare Punkte nicht möglich
