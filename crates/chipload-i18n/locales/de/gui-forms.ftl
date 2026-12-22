# The property forms: an operation, the job settings, tools, DXFs, pictures, texts, parts (crates/chipload-gui/src/app/forms/).

# Depths, shared by the operations. "Through": a button that sets the end depth through the stock.
forms-start-depth = Starttiefe
forms-start-depth-hover = Wo der Schnitt beginnt, gemessen von der Rohteiloberkante nach unten
forms-end-depth = Endtiefe
forms-end-depth-hover = Wo der Schnitt endet, gemessen von der Rohteiloberkante nach unten
forms-groove-width = Rillenbreite
forms-groove-width-hover = Mit einem V-Fräser: wie breit die Rille an der Oberfläche ist. Eine Änderung setzt die Endtiefe.
forms-through = Durch
forms-through-hover = Durch das Rohteil fräsen: die Endtiefe ist seine Dicke plus die Tiefe darunter und folgt der Dicke, wenn sie sich ändert
forms-through-below = Unter Rohteil
forms-through-below-hover = Wie weit der Schnitt unter die Rohteilunterseite geht, in die Opferplatte. Das Rohteil der Aufspannung legt das Höchste fest ({ $depth })
forms-oversize = Übermaß
forms-oversize-disabled = Eine Kontur auf der Linie hat keine Seite, auf der mehr gefräst werden könnte
forms-step-down = Zustellung
# Indented under "Passes": the depth of each pass.

# Cutting direction (milling).
forms-direction = Richtung
forms-climb = Gleichlauf
forms-conventional = Gegenlauf

# Tabs' sloped sides.
forms-flank-angle = Flankenwinkel
forms-flank-angle-hover = Wie steil die Seiten des Haltestegs von seiner flachen Oberseite abfallen. 90° ist ein gerader Steg: das Werkzeug fährt senkrecht hoch und runter. Darunter folgt das Werkzeug der Schräge und taucht nach einem Steg nie senkrecht ein. Eine Flanke hinunter ist eine Rampe: mit einem nicht über Mitte schneidenden Werkzeug nicht steiler als der Rampenwinkel.
forms-flank-straight = gerade
forms-flank-feet = Fuß { $length } je Seite

# How the tool goes down into the material.
forms-entry = Eintauchen
forms-entry-hover = Wie das Werkzeug in das Material eintaucht. Eine Rampe fährt entlang der Bahn hinunter (eine Kontur spiralt um ihren Ring hinab, Pfad folgen fährt beim Hin- und Herfahren hinunter, eine Tasche fährt eine Rampe hinaus und zurück), eine Helix (Taschen) um einen kleinen Kreis, sodass das Werkzeug nicht über Mitte schneiden muss; beide mit dem Arbeitsvorschub.
forms-entry-plunge = senkrecht
forms-entry-ramp = Rampe
forms-entry-helix = Helix
forms-entry-ramp-summary = Rampe { $angle }
forms-entry-helix-summary = Helix r { $radius }, { $angle }
forms-entry-with-lead = { $entry }, Anfahrt { $radius }
forms-helix-radius = Helixradius
forms-helix-radius-hover = Des Kreises, dem die Werkzeugmitte folgt: kleiner als der Werkzeugradius, damit kein Kern stehen bleibt
forms-ramp-angle-sub = Rampenwinkel
forms-ramp-angle = Rampenwinkel
forms-ramp-angle-hover = Das Werkzeug spiralt entlang der Kontur hinunter, nie steiler als dieser Winkel und nie mehr als eine Zustellung pro Umlauf: kein senkrechtes Eintauchen ins Teil. Jeder Durchgang fährt in diesem Winkel hinunter und dann eben weiter; ein steilerer Winkel macht die Rampe kürzer.

# The operation kinds, in the form's title.
forms-kind-profile = Konturfräsen
forms-kind-pocket = Tasche
forms-kind-vcarve = V-Gravur
forms-kind-path = Pfad folgen
forms-kind-chamfer = Fase
forms-kind-holes = Bohrungen
forms-kind-surface = Planfräsen
forms-kind-relief = Relief
forms-operation-number = Bearbeitung { $number }

forms-name = Name
forms-geometry = Geometrie
forms-whole-stock = Das ganze Rohteil
forms-whole-stock-hover = Planfräsen bearbeitet das ganze Rohteil, einmal, unabhängig von den Instanzen
forms-use-selection = Auswahl verwenden
forms-use-selection-count = Auswahl verwenden ({ $count })
forms-use-selection-hover = Durch die auf der Zeichenfläche ausgewählten Konturen ersetzen.
forms-use-selection-disabled = Zuerst Konturen auf der Zeichenfläche auswählen

# A profile's side of the line.
forms-side = Seite
forms-side-inside = innen
forms-side-outside = außen
forms-side-on = auf der Linie
forms-side-choose = — wählen —

# Section titles and their folded summaries. "Cut": how the operation cuts (noun).
forms-section-cut = Schnitt
forms-profile-cut-summary = { $start }–{ $end } { $unit }, Zustellung { $step } { $unit }, { $direction }, Spiralrampe { $ramp }°
forms-pocket-cut-summary = { $start }–{ $end } { $unit }, Zustellung { $step } { $unit }, { $direction }
forms-path-cut-summary = { $start }–{ $end } { $unit }, Zustellung { $step } { $unit }, auf der Linie
forms-chamfer-side-hover = Wo der Abfall ist: außerhalb der Form (Umriss eines Teils) oder innerhalb (Rand eines Lochs oder einer Tasche)
forms-chamfer-cut-summary = { $width } breit, { $depth } tief, { $direction }
forms-chamfer-width = Breite
forms-chamfer-width-hover = Die Breite der Fase an der Oberfläche, von der Linie ins Teil. Die Flanke des V-Fräsers läuft auf der Linie, seine Spitze bleibt im Abfall
forms-chamfer-depth = Tiefe
forms-chamfer-depth-value = { $depth } mit dem { $angle }°-Fräser
forms-chamfer-needs-vbit = braucht einen V-Fräser mit Winkel
forms-chamfer-start-hover = Wo die Kante liegt, von der Materialoberkante nach unten: 0 für die Oberseite, mehr für die Kante einer vorher gefrästen Stufe
forms-chamfer-passes = In Durchgängen
forms-chamfer-passes-hover = Aus: die ganze Fase in einem Durchgang. An: gleiche Durchgänge, nicht tiefer als dies
forms-surface-cut-summary = { $start }–{ $end } { $unit }, Zustellung { $step } { $unit }, seitl. Zustellung { $stepover } × D
forms-relief-cut-summary = { $start }–{ $end } { $unit }, Bahnen unter { $angle }°, Zustellung { $stepover } × D
forms-relief-angle = Bahnen unter
forms-relief-zigzag = Hin und her
forms-vcarve-cut-one-pass = ab { $start }, höchstens { $end } tief, ein Durchgang
forms-vcarve-cut-passes = ab { $start }, höchstens { $end } tief, { $count } Durchgänge

# A pocket's clearing, in rings.
forms-section-clearing = Ausräumen
forms-clearing-summary = Ringe, seitl. Zustellung { $stepover } × D
forms-clearing-summary-rest = Ringe, seitl. Zustellung { $stepover } × D, Rest nach T{ $tool }
forms-stepover = Seitl. Zustellung
forms-stepover-hover = Wie weit jeder Ring weiterrückt, als Anteil des Werkzeugdurchmessers
forms-surface-stepover-hover = Wie weit jede Bahn seitlich weiterrückt, als Anteil des Werkzeugdurchmessers
forms-surface-end-depth-hover = Wie viel oben abgetragen wird, gemessen von der Rohteiloberkante nach unten
forms-surface-margin = Rand
forms-surface-margin-hover = Wie weit die geplante Fläche über die gewählten Formen hinausreicht: der Werkzeugradius erreicht ihre Ecken
forms-section-entry-lead = Eintauchen und Anfahrt
forms-section-entry = Eintauchen

# V-carving.
forms-vcarve-start-depth-hover = Die gravierte Fläche, gemessen von der Rohteiloberkante nach unten (0: die Oberkante; mehr, um in einen Taschenboden zu gravieren)
forms-vcarve-end-depth-hover = Die größte Tiefe der Spitze, ab Rohteiloberkante (end_depth in der Datei). Breitere Striche werden bis dahin graviert und gemeldet
forms-vcarve-passes-hover = Wie viele Durchgänge bis zur Endtiefe. Jeder trägt gleich viel ab, deshalb werden sie nach unten flacher
forms-vcarve-pass-depths = bis { $depths }
forms-passes = Durchgänge
forms-passes-hover = Wie viele Durchgänge die Zustellung bis zur Endtiefe macht, alle gleich tief. Eine Änderung setzt die Zustellung
forms-depth-passes = Tiefendurchgänge
forms-depth-passes-hover = Wie die Tiefe auf Durchgänge verteilt wird: gleiche Last (jeder Durchgang trägt gleich viel ab, deshalb werden sie nach unten flacher) oder eine gewöhnliche Zustellung (gleiche Schritte wie bei einer Tasche; jeder Durchgang trägt mehr ab als der vorige)
forms-depth-passes-equal-load = Gleiche Last
forms-vcarve-step-down-hover = Wie tief jeder Durchgang höchstens geht. Die Durchgänge sind gleich, der letzte auf der Endtiefe
forms-ignore-kinks = Knicke ignorieren
forms-ignore-kinks-hover = Ecken, an denen der Umriss weniger als diesen Winkel abknickt, bekommen keinen Ast der Mittellinie, so fährt der V-Fräser nicht in jeden Knick einer Kurve hoch. Bei 20° bleibt in einem Knick höchstens wenige hundertstel Millimeter stehen; 0° graviert jede Ecke
forms-section-plug = Stopfen
forms-plug-summary = Umriss { $start } tief, Leimspalt { $gap }
forms-plug-start = Stopfen-Starttiefe
forms-plug-start-hover = Wie tief der Umriss des Stopfens in seinem Brett liegt: so tief sitzt seine Stirnseite in der Tasche. Größer als die Starttiefe, kleiner als die Endtiefe
forms-plug-gap = Leimspalt
forms-plug-gap-hover = Wie viel tiefer als sein Umriss das Brett gefräst wird: die Endtiefe weniger die Stopfen-Starttiefe. So weit steht die Rückseite des Stopfens über dem Grundbrett

# The operation's tool. "T3" is tool number 3.
forms-tool = Werkzeug
forms-tool-not-in-project = T{ $tool } (nicht im Projekt)
forms-from-library = Aus Ihrer Bibliothek:
forms-use-cutting-values = Schnittwerte des Werkzeugs verwenden
forms-use-cutting-values-hover = Aus der Bibliothek: Vorschub { $feed } / Eintauchen { $plunge } { $feed_unit }, Zustellung { $step_down }, seitl. Zustellung { $stepover }

forms-section-feeds = Vorschübe
forms-feed = Vorschub
forms-chip-load = Zahnvorschub
forms-chip-load-no-flutes = Schneiden nicht angegeben
forms-chip-load-no-rpm = Drehzahl nicht angegeben
forms-chip-load-missing-hover = In den Eigenschaften des Werkzeugs angeben: Werkzeuge im Browser, dann das Werkzeug.
forms-flutes = Schneiden
forms-flutes-hover = Die Schneiden des Werkzeugs, für den Zahnvorschub. Nicht angehakt: unbekannt.
forms-plunge-feed = Eintauchvorschub

# Rest machining: clear only what a larger tool left.
forms-rest-after = Rest nach
forms-rest-after-hover = Nur räumen, was ein größeres Werkzeug in diesen Formen stehen lässt: die Ecken, die es rund lässt, und die Schlitze, in die es nicht passt. Die Tasche zuerst mit jenem Werkzeug fräsen
forms-rest-none = keiner
forms-rest-endmill = { $diameter } Schaftfräser

# Square inside corners.
forms-corners = Ecken
forms-corners-hover = Innenecken, die ein rundes Werkzeug rund lässt: ein Dogbone geht entlang ihrer Mitte in die Ecke, ein T-Bone entlang der längeren Wand (die Kerbe liegt in der kürzeren), sodass ein eckiges Teil ganz hineinpasst
forms-corners-round = rund
forms-corners-dogbones = Dogbones
forms-corners-tbones = T-Bones
forms-corners-disabled = Eine Kontur auf der Linie hat keine Innenecken
forms-corners-up-to = bis
forms-corners-up-to-hover = Nur Ecken, die so spitz oder spitzer sind (leicht schief gezeichnete 90°-Ecken zählen noch)
forms-corners-chosen = { $count ->
    [one] { $count } Ecke einzeln gewählt
   *[other] { $count } Ecken einzeln gewählt
}
forms-corners-chosen-hover = Ecken, die auf der Zeichenfläche angeklickt und eigens gewählt wurden, egal was die Zeile darüber sagt
forms-corners-reset = Zurücksetzen
forms-corners-reset-hover = Jede Ecke bekommt wieder, was die Zeile darüber sagt

# Holes: drilled, or bored with an endmill round a helix.
forms-holes-drilled-pecks = gebohrt, Entspanen alle { $peck }
forms-holes-drilled-once = in einem Zug gebohrt
forms-holes-bore = Helixbohren, { $step } pro Umdrehung, { $direction }
forms-holes-cut-summary = { $start }–{ $end } { $unit }, { $method }
forms-holes-drill-end-depth-hover = Wo die Bohrerspitze endet, gemessen von der Rohteiloberkante nach unten: der volle Durchmesser endet etwa 0.3 × Bohrerdurchmesser höher
forms-pecks = Entspanen
forms-pecks-hover = Jeweils so tief bohren und dazwischen aus dem Loch fahren, um die Späne zu räumen
forms-in-pecks = mit Entspanen
forms-peck = Hubtiefe
forms-step-per-turn = Steigung
forms-step-per-turn-hover = Wie weit die Helix bei einer Umdrehung höchstens hinunterfährt
forms-bore-ramp-angle-hover = Die Helix ist nie steiler als dieser Winkel
forms-drill-feeds-summary = { $feed } { $unit } abwärts
forms-drill-feed = Bohrvorschub

# How a profile holds its part.
forms-holding-none = keine
forms-holding-tabs = Haltestege
forms-holding-skin = Restschicht
forms-holding-skin-tabs = Restschicht und Haltestege
forms-holding-summary-tabs = { $holding }: { $count } × { $width } { $unit }, { $height } { $unit } hoch
forms-holding-summary-skin = { $summary }, Schicht { $thickness }
forms-section-holding = Halten
forms-hold-the-part = Teil halten
forms-hold-the-part-hover =
    Wie ein ausgeschnittenes Teil an seinem Platz bleibt.
    Haltestege: Brücken, die unten im Schnitt stehen bleiben; das Teil bleibt verbunden, bis Sie es freischneiden.
    Restschicht: eine dünne Schicht bleibt beim Schruppen ringsum stehen, dann fräst ein letzter Umlauf nach allen Ringen der Bearbeitung sie durch. Das Teil ist während dieses Umlaufs lose: fügen Sie Haltestege hinzu, wenn sich die Teile dann nicht bewegen dürfen.
forms-tab-count = Anzahl Stege
# Where a profile's tabs go (docs/specs/tabs-along-grain.md): X and Y name the edges.
forms-tab-placement = Anordnung
forms-tab-placement-hover = Wo jede Kontur ihre Haltestege bekommt, sofern Sie sie nicht von Hand gesetzt haben
forms-tab-around = ringsum
forms-tab-around-hover = Gleichmäßig um die Kontur verteilt, von Ecken weggeschoben
forms-tab-along-x = entlang X
forms-tab-along-x-hover = An der unteren und oberen Kante der Kontur, die in X verlaufen, je zur Hälfte. Mit der Faser entlang der Kante lassen sich die Stege leicht lösen; quer dazu halten sie fester
forms-tab-along-y = entlang Y
forms-tab-along-y-hover = An der linken und rechten Kante der Kontur, die in Y verlaufen, je zur Hälfte. Mit der Faser entlang der Kante lassen sich die Stege leicht lösen; quer dazu halten sie fester
forms-tab-width = Breite
forms-tab-height = Höhe
forms-tabs-placed = { $count ->
    [one] { $count } Haltesteg von Hand gesetzt
   *[other] { $count } Haltestege von Hand gesetzt
}
forms-tabs-placed-hover = Auf der Zeichenfläche gezogene, hinzugefügte oder entfernte Haltestege; Konturen ohne bekommen die Anzahl oben, gleichmäßig verteilt
forms-tabs-reset = Zurücksetzen
forms-tabs-reset-hover = Die Haltestege jeder Kontur werden wieder gesetzt, wie die Anordnung sagt
forms-skin-thickness = Schichtdicke
forms-skin-thickness-hover = Bleibt bis zum letzten Umlauf über der Endtiefe stehen: höchstens eine Zustellung, und dünner als die Haltestege

# A profile's finishing pass.
forms-finish-none = keiner
forms-finish-summary = { $stock } Aufmaß, dann ein Umlauf
forms-finishing-pass = Schlichtgang
forms-finishing-pass-hover = Mit so viel Aufmaß an der Wand schruppen, dann in einem leichten Umlauf auf voller Tiefe abtragen: eine sauberere Wand ohne Stufenspuren. Der Umlauf taucht im Schlitz des Schruppens ein, nie an der fertigen Wand.
forms-finishing-lap = Schlichtumlauf
forms-finishing-disabled = Eine Kontur auf der Linie hat keine Wand zum Schlichten
# The material left on the wall for the finishing lap.
forms-finish-stock = Aufmaß
forms-pocket-finish-summary = Wände { $wall }, Boden { $floor }
forms-pocket-finish-hover = Mit etwas Aufmaß an Wänden und Boden schruppen, dann es abnehmen: ein ebener Gang über den Boden und eine Runde an jeder Wand auf voller Tiefe. Sauberere Wände ohne Stufen und ein genaues Maß für eine Passung.
forms-pocket-finish-tick = schruppen, dann schlichten
forms-pocket-finish-rest = Eine Resttasche ist schon ein leichtes Nacharbeiten
forms-pocket-finish-wall = Wandaufmaß
forms-pocket-finish-wall-hover = An jeder Wand gelassen, auch an Inseln, für die Runde auf voller Tiefe
forms-pocket-finish-floor = Bodenaufmaß
forms-pocket-finish-floor-hover = Über der Endtiefe gelassen, für einen ebenen Gang über den Boden; höchstens die Zustellung. Eine durchgehende Tasche hat keinen Boden: 0

# A pocket's lead-in and lead-out.
forms-lead = Anfahrt
forms-lead-hover = Im Bogen aus der geräumten Tasche an die Wand und wieder weg, damit das Werkzeug nie an der Wand stehen bleibt. Eine Anfahrt ohne Platz wird kleiner oder entfällt (der Bericht sagt es).
forms-lead-in-out = An- und Abfahren
forms-lead-radius = Radius

# The G-code's X0 Y0.
forms-work-zero = Nullpunkt X Y
forms-work-zero-hover = Der Punkt, der im G-Code X0 Y0 wird (Werkstücknullpunkt). Die Geometrie bewegt sich nicht.
forms-zero-drawing-origin = Zeichnungsursprung
forms-zero-stock-centre = Rohteilmitte
forms-zero-stock-bottom-left = Rohteil unten links
forms-zero-stock-bottom-right = Rohteil unten rechts
forms-zero-stock-top-left = Rohteil oben links
forms-zero-stock-top-right = Rohteil oben rechts
forms-zero-point = Punkt
forms-zero-on-stock = Am Rohteil
forms-zero-on-stock-hover = Eine Ecke oder die Mitte anklicken: der Nullpunkt bleibt dort, wenn sich die Rohteilgröße ändert
forms-zero-drawing-origin-button = Zeichnungsursprung
forms-zero-drawing-origin-hover = X0 Y0 dort, wo die Zeichnung ihren eigenen Nullpunkt hat
forms-zero-at = Position
forms-zero-at-hover = Wo der Nullpunkt liegt, in Zeichnungskoordinaten. Ein eingetippter Wert macht ihn zu einem eigenen Punkt.
forms-zero-note = X0 Y0 Z0 des G-Codes. Ihn zu verschieben verschiebt keinen Schnitt, nur die Zahlen im Programm. In der Ansicht auswählen und ziehen: er rastet an den Ecken und der Mitte des Rohteils und am Zeichnungsursprung ein.

# An imported DXF.
forms-file = Datei
forms-units = Einheiten
forms-dxf-inch = Zoll (in mm umgerechnet)
forms-shapes = Formen
forms-section-placement = Position, Drehung und Maßstab
forms-update-dxf = Aus einer DXF oder SVG aktualisieren…
forms-update-dxf-hover = Eine neue Version der Zeichnung: Bearbeitungen behalten ihre Layer
# A button (verb).
forms-remove = Entfernen
forms-remove-dxf-hover = Diese Zeichnungsdatei und ihre Formen entfernen

# A picture traced into shapes.
forms-picture = Bild
forms-picture-pixels = { $width } × { $height } Pixel
forms-traced-as = Nachgezeichnet als
forms-traced-outlines = Umrisse
forms-traced-centre-lines = Mittellinien
forms-traced-none = nicht, ein Hintergrund zum Nachzeichnen

forms-position = Position
forms-picture-reset-position = Ecke des Rahmens auf X0 Y0
forms-rotation = Drehung
forms-instance-number = Instanz { $number }
forms-instance-cut-hover = Eine Instanz, die nicht gefräst wird, bleibt im Projekt, gestrichelt gezeichnet.
forms-instance-cut-check = diese Instanz
forms-instance-mirror-hover = Gespiegelt um die Mitte des Rahmens des Teils, bevor es gedreht wird. Gleichlauf bleibt Gleichlauf.
forms-instance-angle-hover = Gedreht um die Mitte des Rahmens des Teils, Grad gegen den Uhrzeigersinn. In der Ansicht dreht ihr runder Griff sie; Vierteldrehungen rasten innerhalb von 3° ein, Alt dreht frei.
forms-instance-move-x = verschoben X
forms-instance-move-y = verschoben Y
forms-instance-move-hover = Wie weit sie vom Teil, wie gezeichnet, entfernt liegt, nach Spiegeln und Drehen. Ziehen Sie ihren Schatten in der Ansicht, um sie zu verschieben.
forms-instance-note = Mit ihrem Teil verknüpft: die Formen und Bearbeitungen des Teils werden auch hier gefräst.
forms-picture-rotation-hover = Grad gegen den Uhrzeigersinn, beliebiger Winkel, um die Bildmitte. Das Bild wird nachgezeichnet, wie es ist, dann werden seine Formen gedreht.
forms-turn-ccw-hover = 90° gegen den Uhrzeigersinn
forms-turn-cw-hover = 90° im Uhrzeigersinn
forms-picture-reset-rotation = Wie das Bild ist (0°)
forms-width = Breite
forms-picture-width-hover = Die Breite des Bildes vor dem Drehen; die Höhe folgt
forms-picture-height = Höhe { $height }
forms-layer = Layer
forms-picture-layer-hover = Der Layer seiner Formen, für Bearbeitungen, die ihn auswählen
forms-trace-settings = Nachzeichnen…
forms-trace-settings-hover = Schwellwert, Glättung, Umrisse oder Mittellinien, mit Vorschau
forms-remove-picture-hover = Das Bild und seine Formen entfernen

# A text written in a built-in font.
forms-text = Text
forms-text-hover = Was dasteht; Enter beginnt eine neue Zeile
forms-font = Schrift
forms-text-font-missing = Die Schrift „{ $font }“ ist auf diesem Computer nicht vorhanden. Der Text behält seine Buchstaben und wird so gefräst; um Wörter oder Größe zu ändern, wählen Sie eine andere Schrift. Verschieben und Drehen geht weiterhin.
forms-fonts-looking = Schriften werden gesucht…
forms-font-recent = Zuletzt verwendet
forms-font-builtin = Eingebaut
forms-font-computer = Auf diesem Computer
forms-font-computer-none = Keine weiteren Schriften gefunden. Installieren Sie eine oder legen Sie sie in den Ordner fonts Ihres Einstellungsordners.
forms-font-search = Suchen
forms-font-hover = Eine eingebaute Schrift: schlicht, Schreibschrift oder Zierschrift (Benutzerhandbuch: Text)
forms-height = Höhe
forms-text-height-hover = Die Höhe eines Großbuchstabens
forms-anchor = Anker
forms-anchor-hover = Was die Position ist: die untere linke Ecke des Textrahmens oder seine Mitte. Ein zentrierter Text bleibt zentriert, wenn sich Wörter, Schrift oder Größe ändern
forms-anchor-corner = untere linke Ecke
forms-anchor-centre = Mitte
forms-text-reset-position = Auf X0 Y0
forms-text-arc = Auf einem Bogen
forms-text-arc-hover = Den Text entlang eines Kreises um seine Position schreiben, wie auf einer runden Plakette
forms-text-arc-radius = Radius
forms-text-arc-radius-hover = Der Radius des Kreises durch die Mitten der Buchstaben (eine halbe Großbuchstabenhöhe über der Grundlinie); ein oberer und ein unterer Text mit gleichem Radius teilen einen Ring
forms-text-arc-side = Seite
forms-text-arc-side-hover = Oben: die Buchstaben stehen außen und lesen sich im Uhrzeigersinn. Unten: aufrecht unten, gegen den Uhrzeigersinn gelesen
forms-text-arc-top = Oben
forms-text-arc-bottom = Unten
forms-text-arc-angle = Winkel
forms-text-arc-angle-hover = Wie weit der Text auf seinem Kreis von senkrecht oben (oben) oder unten (unten) gedreht ist, gegen den Uhrzeigersinn; er sitzt dort mit seiner Mitte, seinem Anfang oder Ende, je nach Ausrichtung
forms-text-arc-angle-reset = Zurück auf senkrecht oben oder unten
forms-text-arc-centre-hover = Die Mitte des Kreises des Textes auf dem Rohteil, in { $unit }
forms-text-line = Linie
forms-text-line-hover = Wolang der Text geschrieben wird: eine gerade Linie, ein Kreis um seine Position oder eine gezeichnete Form
forms-text-straight = Gerade
forms-text-along = Entlang einer Form
forms-text-along-hover = Den Text entlang einer gezeichneten Form schreiben (Ellipse, Spline, Polylinie …); seine Buchstaben folgen, wenn sich die Form ändert
forms-text-along-none = Zuerst eine Form zeichnen, an der entlang geschrieben wird
forms-text-along-shape = Form
forms-text-along-shape-hover = Die gezeichnete Form, der die Buchstabenmitten folgen; Konstruktion ankreuzen, damit sie nicht gefräst wird
forms-text-along-reversed = Umgekehrt
forms-text-along-reversed-hover = Gegen die Richtung der Form lesen. Die Buchstaben stehen so oder so aufrecht links vom Leser: bei einer gezeichneten Ellipse oder einem Kreis ist umgekehrt oben entlang
forms-text-along-offset = Abstand
forms-text-along-offset-hover = Wie weit die Linie links der Buchstaben neben der Form verläuft (außen, oben an einem Oval); negativ: rechts davon
forms-text-along-position-hover = Der Text sitzt am Punkt der Form, der diesem am nächsten ist, in { $unit }: mit seiner Mitte, seinem Anfang oder Ende, je nach Ausrichtung
forms-text-rotation-hover = Grad gegen den Uhrzeigersinn, beliebiger Winkel, um die Textmitte
forms-text-reset-rotation = Waagerecht (0°)
forms-align = Ausrichtung
forms-align-hover = Wie die Zeilen zueinander ausgerichtet sind
forms-align-left = links
forms-align-centre = Mitte
forms-align-right = rechts
forms-letter-spacing = Zeichenabstand
forms-letter-spacing-hover = Zusätzlicher Abstand zwischen Buchstaben; 0: der der Schrift
forms-line-spacing = Zeilenabstand
forms-line-spacing-hover = Von einer Grundlinie zur nächsten, in Versalhöhen
# After the number: "1.2 × height".
forms-line-spacing-suffix = × Höhe
forms-text-layer-hover = Der Layer seiner Buchstaben, für Bearbeitungen, die ihn auswählen
forms-size = Größe
forms-remove-text-hover = Den Text und seine Buchstaben entfernen

# The job settings. "Stock": the material the parts are cut from.
forms-job-settings = Maschine
forms-section-stock = Rohteil
forms-stock-size = Größe
forms-thickness = Dicke
forms-material = Material
forms-material-hover = Ihre eigenen Vorschübe je Werkzeug, aus Bibliothek > Materialien. Die Wahl gibt jeder Bearbeitung, auch später hinzugefügten, dieses Material und seine Werte. Das Rohteil bleibt, wie es ist
forms-material-none = Keins
forms-material-not-in-library = { $name } (nicht in Ihrer Bibliothek)
forms-material-from = Aus { $name }
forms-material-from-hover = Vorschübe, Zustellung und seitliche Zustellung sind die Werte des Materials für dieses Werkzeug
forms-material-changed = Geändert gegenüber { $name }
forms-material-use = Werte von { $name }
forms-material-use-hover = Mit den Werten des Materials für dieses Werkzeug schneiden
forms-material-save = In { $name } speichern
forms-material-save-hover = Diese Vorschübe, Zustellung und seitliche Zustellung als Werte des Materials für dieses Werkzeug behalten, für die nächsten Aufträge
forms-material-not-in = { $name } hat keine Werte für dieses Werkzeug
forms-material-no-values = { $name } (keine Werte für dieses Werkzeug)
forms-op-material-hover = Ihre eigenen Vorschübe je Werkzeug, aus Bibliothek > Materialien: die Bearbeitung übernimmt die Werte dieses Materials für ihr Werkzeug und folgt ihnen, wenn Sie das Werkzeug wechseln
forms-max-overcut = Max. Tiefe unter Rohteil
forms-max-overcut-hover = Wie weit ein Schnitt unter das Rohteil gehen darf (in die Opferplatte). Schnitte innerhalb davon werden gewarnt; tiefere werden abgelehnt.
forms-stock-position = Rohteillage
forms-stock-corner-at-origin = Ecke im Zeichnungsursprung
forms-stock-corner-at-origin-hover = Die untere linke Ecke des Rohteils am Nullpunkt der Zeichnung: Sie zeichnen in den Koordinaten des Rohteils, alle positiv
forms-stock-centred-on-origin = mittig auf Zeichnungsursprung
forms-stock-centred-on-drawing = mittig auf der Zeichnung
forms-stock-margin = Rand
forms-stock-fits-hover = Die Umrisse der Zeichnung plus der Rand auf jeder Seite, mittig auf der Zeichnung; folgt der Zeichnung
forms-stock-fit = Umriss + Rand
forms-stock-fit-hover = Das Rohteil mittig auf den Umriss der Zeichnung legen und auf Umriss plus Rand bemessen, ihm folgend
forms-stock-fixed-size = Feste Größe
forms-stock-fixed-size-hover = Eine Größe, die Sie eingeben, für eine Platte, die Sie verwenden wollen: mittig auf dem Umriss der Zeichnung oder mit der Ecke im Nullpunkt der Zeichnung (darunter)
forms-drawing-size-note = Zeichnung { $size }
forms-zero-summary = X0 Y0 { $xy } · Z0 { $z }
forms-material-each-op = Jede Bearbeitung kann unter ihrem Werkzeug ein eigenes wählen.
forms-drawing-size-hover = Die Größe der Zeichnungsumrisse (was gefräst wird; ohne Hilfsgeometrie). Der Umriss des Schnitts mit dem Werkzeug steht nach Berechnen im Bericht
forms-z-zero = Z-Null
forms-z-zero-top = Rohteiloberkante
forms-z-zero-bottom = Rohteilunterkante
forms-machine-summary = { $post }, Sicherheitshöhe { $safe_z }, { $spindle }
forms-section-machine = Maschine
forms-from-profile = Aus dem Profil
forms-edit-here = Hier ändern
forms-edit-here-hover = Die Werte der Maschine nur für dieses Projekt ändern; sie bleibt verknüpft und zeigt, was abweicht
forms-safe-z-job = Sicherheitshöhe (dieser Job)
forms-safe-z-hover = Die Höhe für seitliche Eilgänge, über dem Rohteil und seinen Spannmitteln

# The project's tools.
forms-tools = Werkzeuge
forms-add-from-library = Aus Bibliothek hinzufügen…
forms-new-tool = Neues Werkzeug
forms-tool-not-used = nicht verwendet
# $operations: a list of operation numbers, "1, 3".
forms-tool-used-by = Bearbeitungen { $operations }
forms-tool-not-used-long = Von keiner Bearbeitung verwendet
forms-tool-cuts = Fräst Bearbeitungen { $operations }
forms-tool-number = Nummer
forms-tool-number-hover = Die Nummer des Werkzeugs: sein T im G-Code. Die Bearbeitungen, die es nutzen, folgen.
forms-tool-number-taken = T{ $number } gehört einem anderen Werkzeug
forms-remove-tool = Werkzeug entfernen
forms-remove-tool-disabled = Verwendet von Bearbeitungen { $operations }; geben Sie ihnen zuerst ein anderes Werkzeug
# An icon button that puts a value back.
forms-reset = Zurücksetzen

# A DXF's position, rotation and scale.
forms-dxf-reset-position = Zurück an die Stelle aus der Datei (Drehung und Maßstab bleiben)
forms-bottom-left = Unten links
forms-bottom-left-hover = Die Ecke der Zeichnung { $margin } innerhalb der unteren linken Rohteilecke
# A button: centre the drawing on the stock.
forms-centre = Zentrieren
forms-centre-hover = Die Mitte der Zeichnung auf die Mitte des Rohteils
forms-dxf-rotation-hover = Grad gegen den Uhrzeigersinn gegenüber der gezeichneten Datei, beliebiger Winkel, um die Zeichnungsmitte
forms-dxf-reset-rotation = Zurück zum Winkel der Datei (0°)
forms-scale = Maßstab
forms-scale-hover = Gegenüber der gezeichneten Datei, um die Zeichnungsmitte. Werkzeuggrößen, Tiefen und Haltestege werden nicht skaliert.
forms-dxf-reset-scale = Zurück zur Größe der Datei (× 1)

# A part: a group of operations cut one after the other.
forms-part-number = Teil { $number }
# Label of the on/off checkbox (verb): whether the part is cut.
forms-part-cut = Fräsen
forms-part-cut-hover = Aus: das Teil und seine Bearbeitungen bleiben im Projekt, werden aber nicht gefräst
forms-part-cut-check = dieses Teil und seine Bearbeitungen
forms-part-mirror = Spiegeln
forms-instance-setup = Aufspannung
forms-part-boards = Wo es gefräst wird
forms-part-boards-none = Nicht platziert
forms-part-boards-count = { $count } Aufspannungen
forms-part-stock = Rohteil
forms-part-stock-hover = Woraus das Teil gefräst wird. Nichts wird verschoben: auf einer Platte mit anderem Material erhält das Teil einen Hinweis und eine Schaltfläche zum Verschieben
forms-part-stock-any = Jedes Rohteil
forms-part-stock-any-material = Jedes
forms-part-stock-thickness-hover = Angehakt: das Teil wird aus einem Rohteil dieser Dicke gefräst
forms-part-stock-elsewhere = Die Platte dieses Teils hat nicht sein Material
forms-part-stock-move-to = Nach { $setup } verschieben ({ $stock })
forms-part-stock-move-new = In eine neue Aufspannung mit { $stock } verschieben
forms-part-stock-move-hover = Alle Instanzen des Teils werden verschoben; Durchschnitte folgen dieser Platte
forms-part-mirror-hover = Das Teil gespiegelt um die Mittellinie seiner Formen fräsen; die Zeichnung bleibt, wie sie ist. Innen bleibt innen, Gleichlauf bleibt Gleichlauf
forms-part-mirror-none = Nicht gespiegelt
forms-active = Aktiv
forms-active-hover = Neue Bearbeitungen kommen in das aktive Teil. Rechtsklick auf ein Teil aktiviert es
forms-active-yes = ja: neue Bearbeitungen kommen hierher
forms-activate = Aktivieren
forms-operations = Bearbeitungen
forms-operations-none = noch keine
forms-copies-one = eine
forms-copies = Instanzen
forms-parts-note = Teile werden nacheinander gefräst, jedes mit seinen Instanzen.
forms-setup = Aufspannung
forms-setup-cut = Fräsen
forms-setup-cut-hover = Aus: bleibt erhalten, aber keines ihrer Teile wird gefräst
forms-setup-cut-check = diese Aufspannung und ihre Teile
forms-setup-parts = Teile
forms-setup-board = Brett
forms-setup-board-hover = Die Rückseite einer anderen Aufspannung ist dasselbe Brett, gewendet: sie teilt deren Rohteil und Nullpunkt, und ihre Schnitte werden gespiegelt
forms-setup-board-own = Eigenes Brett
forms-setup-board-back = Rückseite von { $setup }
forms-setup-turn = Wenden
forms-setup-turn-hover = Wie das Brett gewendet wird: um seine senkrechte Mittellinie (links nach rechts) oder seine waagrechte (unten nach oben)
forms-setup-turn-left-right = Links nach rechts
forms-setup-turn-top-bottom = Unten nach oben
forms-setup-register = Anlegen mit
forms-setup-register-hover = Passstifte in Bohrungen auf der Wendeachse legen das Brett genau wieder an; eine Anschlagecke verlangt ein genaues Brettmaß
forms-setup-register-pins = Passstiften
forms-setup-register-corner = Einer Anschlagecke
forms-setup-dowels = Passstiftbohrungen
forms-setup-dowels-there = Bearbeitung { $number }
forms-setup-add-dowels = Passstiftbohrungen hinzufügen
forms-setup-add-dowels-hover = Zwei Bohrungen auf der Wendeachse, im Rand, zuerst mit { $front } gefräst: durch das Brett und 8 mm in die Opferplatte, für 8-mm-Stifte
forms-setup-back-side = Rückseite
forms-setup-back-side-hover = Die Aufspannung, die dieses Brett gewendet ist, für Schnitte auf der anderen Seite
forms-setup-back-none = Keine
forms-setup-add-back = Rückseite hinzufügen
forms-setup-add-back-hover = Eine neue Aufspannung: dieses Brett gewendet, mit einem eigenen Teil. Die Rückseite so zeichnen, wie man sie von vorn durch das Brett sieht: ihre Schnitte werden gespiegelt
forms-setup-dowels-open-hover = Die Bearbeitung öffnen, die die Passstiftbohrungen schneidet
forms-setup-remove-dowels-hover = Die Passstiftbohrungen entfernen: ihre Bearbeitung und ihre zwei Kreise
forms-setup-place-dowels = Neu platzieren
forms-setup-place-dowels-hover = Die Passstiftbohrungen dorthin verschieben, wo sie jetzt hingehören, frei von den Schnitten beider Seiten; ein Nullpunkt am ersten Stift geht mit. Nur bevor die Vorderseite bearbeitet ist: dann sind ihre Löcher gebohrt
forms-setup-dowels-none = Noch keine
forms-setup-dowels-none-hover = Die Rückseite wird mit Stiften wieder angelegt, und { $front } hat noch keine Bohrungen dafür
forms-shared-with-front = { $back } ist das Brett von { $front }, gewendet: es teilt dessen Rohteil und Nullpunkt. Dort ändern.
forms-open-front = { $front } öffnen
forms-thinner-after-surfacing = Das Brett ist nach dem Planfräsen von { $front } { $thickness } dick.
forms-setup-make-active = Zur aktiven Aufspannung machen, um Platte und Nullpunkt zu ändern
forms-remove-setup = Aufspannung entfernen
forms-copies-hover = Das Teil noch einmal platziert: jede Instanz fräst dieselben Formen und Bearbeitungen, verschoben, gedreht oder gespiegelt. Fügen Sie eine über das Rechtsklickmenü des Teils hinzu, oder erzeugen Sie unten ein Raster. Klicken Sie eine Instanz in der Ansicht an, um sie zu verschieben oder zu drehen.
forms-instances-none = Alle entfernen
forms-instances-grid = Raster erzeugen
forms-grid-columns = Spalten
forms-grid-rows = Zeilen
# Instance to instance distance, in X and in Y.
forms-pitch-x = Teilung X
forms-pitch-y = Teilung Y
forms-gap = Abstand
forms-gap-hover = Erzeugt das Raster mit der Teilung, die so viel zwischen den Schnitten der Nachbarn lässt.
forms-order = Reihenfolge

# The machine. "Post": the post-processor that writes the G-code.
forms-post = Post
forms-post-yours = { $name } (eigener)
forms-post-folder-hover = Ihre eigenen Postprozessoren gehören in { $folder }
forms-post-builtin-hover = Die eingebauten Postprozessoren
forms-gcode-units = G-Code-Einheiten
forms-gcode-units-hover = Die Einheiten, in denen der G-Code geschrieben wird: mm (G21) oder Zoll (G20), wie Ihre Steuerung eingestellt ist. Alles andere im Projekt bleibt in mm
forms-gcode-mm = mm (G21)
forms-gcode-inch = Zoll (G20)
forms-spindle = Spindel
forms-spindle-cw = Rechtslauf (M3)
forms-spindle-ccw = Linkslauf (M4)
forms-max-feed = Max. Vorschub
forms-tool-changes = Werkzeugwechsel
forms-tool-changes-hover = Mit mehreren Werkzeugen: eine G-Code-Datei je Werkzeug (zwischen den Dateien das Werkzeug wechseln und Z-Null setzen) oder eine Datei mit M6-Werkzeugwechseln, die Ihr Sender ausführt (GRBL selbst lehnt M6 ab)
forms-tool-change-files = eine Datei je Werkzeug
forms-tool-change-program = eine Datei mit M6 (Ihr Sender führt den Wechsel aus)
forms-travel = Verfahrweg X Y Z
forms-max-feed-not-set = nicht gesetzt
forms-path-blend = Bahnüberschleifen
forms-path-blend-hover = Wie weit LinuxCNC Ecken abrunden darf, um in Bewegung zu bleiben (G64 P): 0 hält an jeder Ecke; höchstens 0,05 mm. Ohne Haken der Wert des Postprozessors.
forms-path-blend-default = { $value } (Vorgabe des Postprozessors)
forms-travel-not-checked = nicht geprüft
forms-revert-hover = „{ $name }“ hat { $value }: klicken, um das zu übernehmen
forms-post-yours-copied = Eigener, ins Projekt kopiert
forms-post-changed = Ihre Postprozessor-Datei hat sich geändert
forms-post-update = Aktualisieren
forms-post-update-hover = Den Postprozessor in seinem jetzigen Stand ins Projekt kopieren
forms-post-file-missing = Eigener; das Projekt behält seine Kopie (die Datei ist nicht vorhanden)

# A tool's values.
forms-tool-type = Typ
forms-diameter = Durchmesser
forms-diameter-hover = Der Schneidendurchmesser, nicht der des Schafts: bei einem V-Fräser die breiteste Stelle seiner Schneide
forms-spindle-speed = Drehzahl
forms-centre-cutting = Über Mitte schneidend
forms-yes = ja
forms-no = nein
forms-unknown = unbekannt
forms-angle = Winkel
forms-angle-hover = Der Spitzenwinkel des V; die V-Gravur braucht ihn
forms-tip = Spitze
forms-tip-hover = Der Durchmesser der flachen Spitze; nicht gesetzt gilt als spitz
forms-pointed = spitz
forms-corner-radius = Eckenradius
forms-corner-radius-hover = Der Radius der gerundeten Ecken (Torusfräser): Reliefs werden mit seiner echten Form gefräst, Taschen behalten eine Hohlkehle an den Wänden. Nicht gesetzt: scharfe Ecken
forms-square = scharf

# A rest pass of a pocket: a smaller tool clears what the one before left.
forms-rest-pass-of = Bearbeitung { $number }
forms-rest-pass-of-named = Bearbeitung { $number } ({ $name })
forms-rest-pass-facts = { $start }–{ $end } { $unit }, Übermaß { $clearance } { $unit }, { $direction }
forms-rest-pass = Restdurchgang
forms-rest-of = Rest von
forms-rest-of-hover = Er fräst die Formen und Tiefen seiner Tasche und räumt nur, was das Werkzeug davor stehen lässt
# A button: show the pocket.
forms-open = Öffnen
forms-from-pocket = Von der Tasche
forms-after-tool = Nach Werkzeug
forms-after-tool-hover = Er räumt, was dieses Werkzeug stehen lässt: das der Tasche oder des Durchgangs davor
forms-cut-it = Fräsen
forms-cut-it-hover = Aus: behalten, aber nicht gefräst
forms-rest-pass-note = Wird nach den benachbarten Taschen seiner Tasche mit demselben Werkzeug gefräst, alle ihre Restdurchgänge zusammen: das kleine Werkzeug kommt nur einmal.
forms-remove-rest-pass = Restdurchgang entfernen
forms-floor-pass = Bodendurchgang
forms-floor-of = Boden von
forms-floor-of-hover = Er fräst die Formen seiner V-Gravur bis zu deren Endtiefe, mit Abstand zu den schrägen Wänden
forms-from-vcarve = Von der V-Gravur
forms-floor-pass-facts = { $start }–{ $end } { $unit }, { $inset } { $unit } innerhalb der Kontur
forms-floor-pass-note = Wird vor den benachbarten V-Gravuren mit demselben V-Fräser gefräst, alle ihre Bodendurchgänge zusammen. Wo der Schaftfräser nicht hinkommt, räumt der V-Fräser entlang der Mittellinie nach.
forms-remove-floor-pass = Bodendurchgang entfernen
forms-floor-hint = Lässt einen Teil des Bodens stehen: einer von höchstens { $largest } würde ihn ganz ausräumen.
forms-floor-hint-library = In Ihrer Bibliothek: { $tools }

# Font styles, headings in the font list.
forms-font-plain = Schlicht
forms-font-script = Schreibschrift
forms-font-display = Zierschrift
forms-font-single-line = Einlinig
forms-font-arabic = Arabisch
forms-explode-dxf = Auflösen…
forms-explode-dxf-hover = Die Formen dieser DXF in gezeichnete Formen umwandeln, die Sie bearbeiten können; die Verknüpfung zur DXF-Datei geht verloren

## The Statistics section of an operation (docs/specs/operation-statistics.md)
forms-section-statistics = Statistik
forms-statistics-time = Zeit
forms-statistics-length-time = { $length }, { $time }
forms-statistics-cutting = Fräsen
forms-statistics-cutting-hover = Vorschubbewegungen zur Seite: Geraden, Bögen, Rampen und Helixe, in 3D gemessen
forms-statistics-plunging = Eintauchen
forms-statistics-plunging-hover = Vorschubbewegungen gerade nach unten oder oben: Eintauchen und Bohren
forms-statistics-rapids = Eilgänge
forms-statistics-rapids-hover = Eilgänge (G0), nach oben und unten mitgezählt
forms-statistics-lifts = Anheben
forms-statistics-lifts-hover = Wie oft das Werkzeug im Eilgang nach oben fährt: zwischen den Bahnen und bei jedem Hub einer Tieflochbohrung
forms-statistics-copies = Für { $copies } Instanzen, das Teil eingeschlossen.
forms-statistics-generate = Erzeugen (F5), um die Statistik zu sehen.
forms-statistics-generating = Wird erzeugt…
forms-statistics-failed = Nicht erzeugt: siehe den Bericht.
forms-statistics-off = Aus: wird nicht gefräst.
forms-statistics-out-of-date = veraltet
forms-statistics-not-generated = nicht erzeugt
forms-statistics-off-summary = aus
forms-statistics-operations-hover = Die hier gezählten Bearbeitungen mit ihren Rest- und Bodendurchgängen: die gefrästen
forms-statistics-empty = Keine Bearbeitungen.
forms-statistics-empty-summary = keine Bearbeitungen
forms-slot-feed = Vorschub Nut
forms-slot-feed-hover = Der Vorschub der Ringe über die volle Breite: der erste Ring jeder Tiefe und der erste jedes Zweigs. Leer: der Vorschub
forms-slot-step-down = Zustellung Nut
forms-slot-step-down-hover = Die Ringe über die volle Breite gehen in Schritten von höchstens dieser Tiefe bis zu jeder Tiefe, bevor die anderen Ringe die ganze Zustellung auf einmal schneiden
forms-pocket-step-down-hover = Die größte Tiefe jedes Durchgangs; die Ringe mit seitlicher Zustellung schneiden sie auf einmal
forms-material-speed-differs = Die Werte von { $name } gelten für { $rpm } rpm; das Werkzeug läuft mit { $runs }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
forms-relief-depth = Tiefe
forms-relief-depth-hover = Wie tief das Relief geht: die Tiefe seines Modells. Hier geändert, ändert sich das Modell und jedes Relief daraus
forms-relief-stepover-hover = Der Abstand der Bahnen als Anteil des Werkzeugdurchmessers: kleiner ist glatter und langsamer
forms-relief-ridge = Rillen
forms-relief-ridge-hover = Die Höhe der Rillen, die der Kugelfräser auf ebenem Grund zwischen seinen Bahnen stehen lässt. Unter 0,02 mm zeigt Holz sie nicht; eine feinere Zustellung dauert dann nur länger
forms-relief-deep = { $depth } tief mit diesem Werkzeug allein: füge einen Schruppdurchgang hinzu (Rechtsklick auf das Relief), damit der Kugelfräser nicht alles abträgt
forms-section-rim = Rand
forms-rim-none = keiner
forms-rim-summary = { $width } um { $shape }, Rampe { $angle }°
forms-rim-hover = Eine ebene Fläche auf dem Boden des Reliefs rundum, dann eine Rampe hinauf zur Plattenoberfläche: Das Modell steht nicht in einem Graben, und jede Bahn beginnt an der Oberfläche
forms-rim-shape = Um
forms-rim-outline = den Umriss
forms-rim-box = ein Rechteck
forms-rim-width = Breite der Fläche
forms-rim-width-hover = Wie weit die ebene Fläche am Boden vom Umriss oder vom Rechteck um das Modell reicht
forms-rim-corner = Eckradius
forms-rim-ramp = Rampe
forms-rim-ramp-hover = Die Steigung von der ebenen Fläche bis zur Plattenoberfläche, von der Waagrechten gemessen: bei 45° reicht sie so weit hinaus, wie das Relief tief ist; 90° ist eine senkrechte Wand
forms-relief-angle-hover = Die Richtung der Bahnen ab X. Bahnen schräg zu den langen Kanten des Modells hinterlassen weniger Spuren
forms-relief-zigzag-hover = Hin und her entlang der Bahnen, oder jede Bahn in dieselbe Richtung, mit Abheben dazwischen
forms-roughing-pass = Schruppdurchgang
forms-roughing-of = Schruppen von
forms-roughing-of-hover = Das Relief, das dieser Durchgang vor dem Schlichten schruppt
forms-from-relief = Vom Relief
forms-roughing-facts = { $start }–{ $end } { $unit }, Bahnen unter { $angle }°
forms-roughing-step-down-hover = Der Abstand der Ebenen: das Material wird Ebene für Ebene abgetragen
forms-roughing-allowance = Aufmaß
forms-roughing-allowance-hover = Was für das Schlichten auf dem Modell stehen bleibt, ringsum: auch an steilen Flanken
forms-roughing-note = Direkt vor dem Relief gefräst. Er schneidet nie breiter, als die Schlichtbahn reicht, und das Programm wird geprüft, damit das Aufmaß am Modell bleibt.
forms-remove-roughing = Schruppdurchgang entfernen
forms-smoothing-pass = Glättdurchgang
forms-smoothing-of = Glätten von
forms-smoothing-of-hover = Das Relief, das dieser Durchgang nach dem Schruppen glättet
forms-smoothing-facts = { $start }–{ $end } { $unit }
forms-smoothing-angle = Bahnen bei
forms-smoothing-angle-hover = Die Richtung der Bahnen von X aus. Quer zu den Schruppbahnen nimmt er deren Stufen weg
forms-smoothing-allowance-hover = Was rundum für die Schlichtbahn am Modell bleibt: meist das Aufmaß des Schruppens
forms-smoothing-note = Nach dem Schruppdurchgang und vor dem Relief geschnitten, der Oberfläche einmal folgend. Das Programm wird geprüft, damit das Aufmaß am Modell bleibt.
forms-remove-smoothing = Glättdurchgang entfernen
forms-add-smoothing = Glättdurchgang hinzufügen
forms-add-smoothing-hover = Das Schruppwerkzeug folgt der Oberfläche noch einmal, quer zu diesen Bahnen, und nimmt die Stufen an Hängen weg
forms-rim-hull = Voller
forms-rim-hull-hover = Wie weit der Umriss des Rands aufgefüllt wird: 0 % folgt dem Umriss des Modells mit allen Einbuchtungen; mehr füllt erst schmale, dann breitere Einbuchtungen; 100 % geht wie ein Gummiband um das Modell (seine konvexe Hülle). Die Rampe behält ihren Winkel.
forms-picture-white-high = Weiß ist oben
forms-picture-white-high-hover = Die weißen Teile des Bilds sind die Oberseite des Reliefs, die schwarzen der Boden; abwählen für eine Tiefenkarte, die es umgekehrt hält
forms-picture-smoothing = Glättung
forms-picture-smoothing-hover = Eine Unschärfe über den Höhen, ihr Radius auf der Platte: nimmt Pixelrauschen und das Korn eines Fotos weg; 0 lässt das Bild, wie es ist
forms-picture-background = Hintergrund
forms-picture-background-hover = Die dunkelsten Grautöne bis zu diesem Anteil sind Hintergrund, nicht das Modell: der Umriss geht um den Rest, und der Rand darum. 0 % nimmt das ganze Bild
forms-picture-gamma = Gamma
forms-picture-gamma-hover = Die Höhen gebogen: über 1 flacherer Grund und steilere Spitzen, unter 1 umgekehrt; 1 wie das Bild
forms-picture-kind = Art
forms-picture-kind-hover = Tiefenkarte: die Helligkeit des Bilds ist die Höhe. Aufgeblasen: seine schwarz-weißen Formen, jede von ihrem Rand aufsteigend, für Logos und Schrift
forms-picture-kind-depth = Tiefenkarte
forms-picture-kind-inflate = Aufgeblasen
forms-picture-threshold = Schwelle
forms-picture-threshold-hover = Grautöne dunkler als dieser sind schwarz: die Formen. Automatisch wählt ihn aus dem Bild
forms-picture-automatic = Automatisch
forms-picture-invert = Umkehren
forms-picture-invert-hover = Weiß ist die Form, nicht Schwarz
forms-picture-profile = Profil
forms-picture-profile-hover = Wie eine Form von ihrem Rand aufsteigt: rund, ein Kissen; gerade, ein Grat entlang jedes Strichs, wie gemeißelt
forms-picture-profile-round = Rund
forms-picture-profile-straight = Gerade
forms-picture-reach = Reichweite
forms-picture-reach-hover = Wie weit vom Rand nach innen eine Form weiter steigt: alles Breitere wird auf voller Tiefe flach. Automatisch: die halbe Breite der breitesten Form, sodass nichts flach wird. Für Schrift etwa ein halber Strich
forms-kind-flute = Kannelur
forms-flute-cut-summary = { $depth } tief, Rampen { $start } / { $end }, { $shape }
forms-flute-start-hover = Wo die Enden der Kannelur liegen, von der Rohteiloberseite gemessen: 0 für oben, mehr für eine Kannelur im Boden einer Tasche
forms-flute-depth = Tiefe
forms-flute-depth-hover = Wie tief die Kannelur in ihrer Mitte ist, von der Rohteiloberseite gemessen
forms-flute-width-value = oben { $width } breit
forms-flute-passes-hover = Aus: die ganze Kannelur in einem Durchgang. Ein: gleiche Durchgänge, nicht tiefer als dieser Wert, alle mit denselben Rampen
forms-flute-ramp-start = Anfangsrampe
forms-flute-ramp-start-hover = Wie weit entlang der Form vom ersten Ende (wie gezeichnet) die Kannelur ihre Tiefe erreicht. 0: ein gerades Ende
forms-flute-ramp-end = Endrampe
forms-flute-ramp-end-hover = Wie weit vor dem letzten Ende der Form die Kannelur zu steigen beginnt. 0: ein gerades Ende
forms-flute-ramp = Rampe
forms-flute-ramp-hover = Gerade: gleichmäßig. Gebogen: an der Oberfläche am steilsten, sanft in den Boden übergehend, ohne sichtbare Kante am Rampenende
forms-ramp-straight = gerade
forms-ramp-curved = gebogen
forms-kind-pattern = Muster
forms-section-pattern = Muster
forms-pattern = Muster
forms-pattern-summary = { $kind }, Abstand { $spacing }
forms-pattern-lines = Linien
forms-pattern-cross = Kreuzschraffur
forms-pattern-rings = Ringe
forms-pattern-waves = Wellen
forms-pattern-spacing = Abstand
forms-pattern-spacing-hover = Von der Mitte einer Nut zur nächsten
forms-pattern-angle = Winkel
forms-pattern-angle-hover = Die Richtung der Linien zur X-Achse, gegen den Uhrzeigersinn
forms-pattern-between = Winkel dazwischen
forms-pattern-between-hover = Der Winkel zwischen den beiden Linienscharen: 90° gibt Quadrate, 60° Rauten
forms-pattern-wavelength = Wellenlänge
forms-pattern-height = Höhe
forms-pattern-height-hover = Die Höhe der Welle, von oben bis unten
forms-pattern-inside = Innerhalb der Kante
forms-pattern-inside-hover = Ein: die Nuten enden eine halbe Nutbreite vor der Linie und meiden die Löcher. Aus: sie laufen bis an die Linie
forms-pattern-cut-summary = { $depth } tief
forms-pattern-width-value = jede Nut oben { $width } breit
forms-pattern-ends = Enden
forms-pattern-ends-hover = 0: gerade Enden. Mehr: jede Nut läuft auf dieser Länge ein und aus, mit einer V-Fräse spitz endend
forms-kind-prism = Prisma
forms-prism-cut-summary = Kanten höchstens { $depth } tief, { $direction }
forms-prism-start-hover = Wo die Oberfläche liegt, von der Rohteiloberseite gemessen: 0 für oben, mehr für ein Prisma im Boden einer Tasche
forms-prism-max-depth = Größte Tiefe
forms-prism-max-depth-hover = Aus: die Kanten gehen so tief, wie Formen und Fräserkegel es brauchen, der Grat an der Oberfläche. Ein: nicht tiefer als dieser Wert, oben flach: abgeschrägte Formen
forms-prism-flat-top = Oben flach
forms-prism-deepest-value = Kanten höchstens { $depth } tief mit der { $angle }°-Fräse
forms-pattern-dashes = Striche
forms-pattern-herringbone = Fischgrät
forms-pattern-scales = Schuppen
forms-pattern-sunburst = Strahlenkranz
forms-pattern-length = Strichlänge
forms-pattern-gap = Lücke
forms-pattern-radius = Radius
forms-pattern-pitch = Teilung
forms-pattern-pitch-hover = Der Abstand der Striche entlang jedes Rings
forms-pattern-whole = Nur ganze Striche
forms-pattern-whole-hover = Ein: ein Strich, den Rand oder Loch schneiden würde, entfällt, so behält jeder Strich beide spitzen Enden. Aus: Striche werden am Rand abgeschnitten
forms-kind-moulding = Profilfräsung
forms-moulding-cove = Hohlkehle
forms-moulding-roundover = Abrundung
forms-moulding-ogee = Karnies
forms-moulding-bead = Rundstab
forms-moulding-flute = Kannelur
forms-moulding-shape = gezeichnete Form
forms-moulding-left = links des Pfads
forms-moulding-right = rechts des Pfads
forms-moulding-summary = { $profile }, { $side }
forms-section-profile = Profil
forms-moulding-profile = Profil
forms-moulding-width = Breite
forms-moulding-shape-id = Form
forms-moulding-shape-hover = Die gezeichnete offene Form als Querschnitt: nach rechts quer, nach oben; als Konstruktionsgeometrie zeichnen
forms-moulding-side-hover = Wo das Profil liegt: außen oder innen an einem geschlossenen Pfad, links oder rechts eines offenen wie gezeichnet
forms-moulding-square = gerade
forms-moulding-round = rund
forms-moulding-taper = auslaufend
forms-moulding-ends = Enden
forms-moulding-ends-hover = Wie die Profilfräsung an einem offenen Pfad endet: gerade bis zum Ende, um den Endpunkt gedreht wie ein angehaltener Fräser, oder ins Brett auslaufend
forms-moulding-taper-length = Auslauflänge
forms-moulding-cut-summary = Zustellung { $stepover }, { $direction }
forms-moulding-stepover = Zustellung
forms-moulding-stepover-hover = Der Abstand der Bahnen quer zum Profil: kleiner, glatter
forms-moulding-preview-hover = Das Profil im Schnitt, maßstäblich: das Brett mit dem eingefrästen Profil, der Pfad an der Marke
forms-section-pieces = Stücke
forms-pieces-on = In Stücken fräsen
forms-pieces-on-hover = Eine Form, größer als Ihre Bretter, als Puzzle gefräst: Nähte teilen sie in Stücke, die je auf ein Brett passen, verbunden durch Nasen oder Zinken. Jedes Stück ist ein eigenes Programm.
forms-pieces-off = ein Brett
forms-pieces-board = Bretter
forms-pieces-board-hover = Die Bretter, die Sie haben: jedes Stück passt mit seinen Verbindungen und dem Rand auf eines.
forms-pieces-grid = Raster
forms-pieces-grid-auto = So wenige wie möglich
forms-pieces-joint = Verbindung
forms-pieces-knobs = Puzzlenasen
forms-pieces-fingers = Zinken
forms-pieces-size = Verbindungsgröße
forms-pieces-size-hover = Der Kopf einer Nase im Durchmesser, oder die Länge einer Zinke. Die engste Kurve muss zum Ausschneidewerkzeug passen: bei Nasen darf der Werkzeugradius plus Spiel höchstens ein Fünftel der Größe sein.
forms-pieces-spacing = Abstand
forms-pieces-spacing-hover = Von Nase zu Nase, oder eine Zinke und eine Lücke, entlang einer Naht: mindestens zwei Verbindungsgrößen.
forms-pieces-clearance = Spiel
forms-pieces-clearance-hover = Der Raum zwischen zwei Stücken an einer Naht, für den Leim. Jedes Stück gibt die Hälfte.
forms-pieces-shift-x = Naht { $seam } entlang X
forms-pieces-shift-y = Naht { $seam } entlang Y
forms-pieces-shift-hover = Verschieben Sie die Naht von ihrem gleichmäßigen Platz, um sie aus einem Buchstaben oder einer schmalen Stelle zu halten.
