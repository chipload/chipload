# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses, planning notes, the time estimate, chip loads and the
# drawing's facts. A length or feed argument brings its own unit ("12.5 mm",
# "1200 mm/min").

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = il post-processore { $post } scrive solo G-code in mm (la sua configurazione non elenca "{ $units }" in units)

## Planning notes

pipeline-drawing-outside-stock = Il disegno esce dal grezzo
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = Le { $count } istanze tagliano da X{ $x0 } a { $x1 }, da Y{ $y0 } a { $y1 }, oltre il grezzo ({ $stock_x } × { $stock_y }); controlli il grezzo o le istanze del pezzo.
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = Pezzo { $part }: le { $count } istanze tagliano da X{ $x0 } a { $x1 }, da Y{ $y0 } a { $y1 }, oltre il grezzo ({ $stock_x } × { $stock_y }); controlli il grezzo o le istanze del pezzo.
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label }: il layer "{ $layer }" è in { $sources }; li taglia tutti. Limitalo a uno (seleziona il layer sotto quel DXF nel Browser)
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } e { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = immagine { $id }
pipeline-source-drawn = forme disegnate

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } s
pipeline-duration-minutes = { $minutes } min { $seconds } s
pipeline-duration-hours = { $hours } h { $minutes } min
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = Tempo stimato: { $total } (taglio { $cutting }, rapidi { $rapids }, mandrino { $spindle }){ $changes ->
    [0] {""}
    [one] , più { $changes } cambio utensile
   *[other] , più { $changes } cambi utensile
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}Pezzo { $number } ({ $name }): { $time }
pipeline-estimate-part-counted = {"  "}Pezzo { $number } ({ $name }): { $time }; { $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label }: { $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label }: { $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}File { $number }: { $time }
pipeline-counts = taglio { $cutting }, affondamento { $plunging }, rapidi { $rapids }, { $lifts ->
    [one] { $lifts } risalita
   *[other] { $lifts } risalite
}
pipeline-estimate-counts = {"  "}In tutto: { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label }: { $time }; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }: { $time }; { $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}Agli avanzamenti programmati (rapidi a { $rate }, valore ipotizzato: imposta l'avanzamento massimo della macchina per una stima migliore); accelerazioni e angoli allungano il tempo reale.
pipeline-estimate-rapids = {"  "}Agli avanzamenti programmati (rapidi all'avanzamento massimo della macchina, { $rate }); accelerazioni e angoli allungano il tempo reale.

## Chip load

pipeline-chip-load-title = Avanzamento per dente (all'avanzamento di taglio):
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label }: { $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = imposta i taglienti dell'utensile per vedere l'avanzamento per dente
pipeline-chip-load-no-rpm = imposta la velocità mandrino dell'utensile per vedere l'avanzamento per dente
pipeline-chip-load-no-tool = nessun utensile
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = Avanzamento per dente: lo spessore del truciolo asportato da ogni tagliente, avanzamento / (velocità mandrino × taglienti). Troppo sottile e l'utensile sfrega e si surriscalda; troppo spesso e può rompersi. Dipende dal materiale, dall'utensile e dalla macchina; come indicazione di massima, legno e plastiche con utensili da { $small_tool }–{ $large_tool } accettano spesso { $wood_low }–{ $wood_high }, l'alluminio { $aluminium_low }–{ $aluminium_high }. Verifica i valori del produttore dell'utensile.

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = Unità: { $units } (da { $from ->
    [dxf] dxf
    [svg] svg
   *[user] utente
})
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = Ingombro: X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = Importate: { $items }
pipeline-report-flattened = Appiattite: { $items }
pipeline-report-ignored = Ignorate: { $items }
pipeline-report-no-issues = Anomalie: nessuna
pipeline-report-issues = Anomalie ({ $count }):
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] avviso
   *[error] errore
}] { $issue }
pipeline-report-issue-on = { $issue } (contorno { $contour })
pipeline-report-contours = Contorni ({ $count }):
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } layer { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] aperto
    [invalid] NON VALIDO
    [hole] foro
   *[outer] esterno
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = riga { $line }: { $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = file { $file }: { $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = file { $file }, riga { $line }: { $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = Verifica del G-code non riuscita:
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = Il disegno (da X{ $x0 } a { $x1 }, da Y{ $y0 } a { $y1 }) esce dal grezzo ({ $width } × { $length }); controlla il grezzo del piazzamento.

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = il progetto ha { $count } DXF ({ $dxfs }): indica quale posizionare
pipeline-no-dxf = non esiste il DXF { $id }
pipeline-place-nothing-imported = il progetto non ha un disegno importato da spostare
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = il disegno importato
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = impossibile spostare il disegno di ({ $dx }, { $dy })
pipeline-place-already-there = Il disegno è già lì; nulla è stato spostato.
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = Ruotato { $what } di { $degrees }° in senso { $direction ->
    [ccw] antiorario
   *[cw] orario
}
pipeline-place-reset = Riportato { $what } dove lo colloca il DXF
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = Scalato { $what } ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled } (ora { $width } × { $height })
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = Spostato { $what } di X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done }; ora è { $placement }.
pipeline-place-moved-starts = { $count ->
    [one] Spostato con esso anche { $count } punto iniziale.
   *[other] Spostati con esso anche { $count } punti iniziali.
}
pipeline-place-moved-corners = { $count ->
    [one] Spostata con esso anche { $count } scelta d'angolo.
   *[other] Spostate con esso anche { $count } scelte d'angolo.
}
pipeline-place-moved-tabs = { $count ->
    [one] Spostato con esso anche { $count } ponticello posto a mano.
   *[other] Spostati con esso anche { $count } ponticelli posti a mano.
}
pipeline-place-drawn-stay = Le forme disegnate in Chipload restano dove sono.
pipeline-place-other-dxfs-stay = Gli altri DXF restano dove sono.
pipeline-place-work-zero-stays = Lo zero pezzo resta nel punto X{ $x }, Y{ $y }; controlla che sia ancora dove lo vuoi.
pipeline-place-margin = il margine deve essere 0 o più, trovato { $got }
pipeline-place-stock-follows = il grezzo è centrato sul disegno e lo segue, quindi allineare il disegno al grezzo non cambia nulla: scegli prima una posizione del grezzo nell'origine del disegno
pipeline-cut-outline = Contorno del taglio: { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, utensile compreso): il grezzo più piccolo che contiene il lavoro.
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = la rotazione deve essere un numero di gradi, trovato { $got }
pipeline-place-scale = la scala deve essere un numero maggiore di 0, trovato { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = così il disegno sarebbe scalato ×{ $factor } rispetto al DXF; deve restare tra ×{ $min } e ×{ $max }
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = { $what ->
    [height] l'altezza
   *[width] la larghezza
} deve essere maggiore di 0, trovato { $got }
pipeline-place-no-size = il disegno importato non ha { $what ->
    [height] altezza
   *[width] larghezza
} da scalare
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = come nel DXF
pipeline-placement-from-dxf = { $parts } rispetto al DXF
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = scalato ×{ $factor }
pipeline-placement-turned = ruotato di { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = spostato di X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count ->
    [one] { $count } forma da spline o ellissi era approssimata entro { $within } alla dimensione precedente; scalata ×{ $factor }, può discostarsi fino a { $off } dalla sua curva. Aggiorna dal DXF per approssimarla di nuovo a questa dimensione.
   *[other] { $count } forme da spline o ellissi erano approssimate entro { $within } alla dimensione precedente; scalate ×{ $factor }, possono discostarsi fino a { $off } dalle loro curve. Aggiorna dal DXF per approssimarle di nuovo a questa dimensione.
}
pipeline-scale-contours = { $was } contorni chiusi prima, { $now } ora: le interruzioni vengono unite entro { $within } alla nuova dimensione. Controlla il report di importazione e le selezioni delle lavorazioni.
# --units is an option of the command line.
pipeline-scale-units = Se le unità del DXF sono sbagliate, impostale invece all'aggiornamento (--units), così il progetto le registra.

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = Aggiunto { $file } come { $kind } { $id } "{ $name }": { $count ->
    [one] { $count } forma
   *[other] { $count } forme
}.
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count ->
    [one] La lavorazione { $operations } continua a tagliare solo { $name }: anche il nuovo DXF ha i suoi layer.
   *[other] Le lavorazioni { $operations } continuano a tagliare solo { $name }: anche il nuovo DXF ha i loro layer.
}
pipeline-dxf-removed = Rimosso il { $kind } { $id } "{ $name }" e { $count ->
    [one] la sua { $count } forma
   *[other] le sue { $count } forme
}.
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label }: le forme { $shapes } non esistono più; scegli di nuovo la sua geometria
pipeline-dxf-gone = { $label }: il suo DXF non c'è più; scegli di nuovo la sua geometria
pipeline-dxf-updated = Aggiornato da { $file }: { $unchanged } invariate, { $changed } cambiate, { $added } aggiunte, { $removed } rimosse.
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = Posizionato come prima: { $placement }.
pipeline-dxf-geometry-changed = { $label }: geometria cambiata (forme { $shapes }); controlla il suo percorso utensile
pipeline-dxf-layer-updated = { $label }: il layer { $layer } ora usa il disegno aggiornato; controlla il suo percorso utensile

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = Lavorazione { $number }: { $count ->
    [one] la sua { $count } forma esclusa è stata ritrovata.
   *[other] le sue { $count } forme escluse sono state ritrovate.
}
pipeline-left-out-lost = Lavorazione { $number }: { $count ->
    [one] { $count } forma esclusa non ritrovata
   *[other] { $count } forme escluse non ritrovate
}: scegli di nuovo le forme da escludere.
pipeline-no-image = non esiste l'immagine { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = scrittura dell'immagine: { $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images: impossibile leggere il file dell'immagine { $id }: { $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = Vettorizzata { $file } ({ $width } × { $height }, soglia { $threshold }{ $picked ->
    [yes] , scelta dall'immagine
   *[no] {""}
}): { $count } { $lines ->
    [yes] { $count ->
        [one] linea mediana
       *[other] linee mediane
    }
   *[no] { $count ->
        [one] forma
       *[other] forme
    }
} sul layer { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }): non vettorizzata, uno sfondo su cui disegnare
pipeline-image-nothing-black = Niente è nero: cambia la soglia, o inverti se l'immagine è chiara su scuro.
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = Tratti larghi da { $narrow } a { $wide }: tagliali con un segui percorso.
pipeline-image-closed-lines = { $count ->
    [one] { $count } linea chiusa: una contornatura o una tasca può tagliare attorno a essa, come attorno a qualsiasi contorno.
   *[other] { $count } linee chiuse: una contornatura o una tasca può tagliare attorno a esse, come attorno a qualsiasi contorno.
}
pipeline-image-dots = { $count ->
    [one] { $count } punto troppo piccolo per una linea mediana escluso.
   *[other] { $count } punti troppo piccoli per una linea mediana esclusi.
}
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count ->
    [one] { $count } macchiolina più piccola di { $area } mm² scartata.
   *[other] { $count } macchioline più piccole di { $area } mm² scartate.
}
pipeline-image-black-at-border = Il nero tocca il bordo dell'immagine e viene chiuso lungo di esso; se è lo sfondo, inverti.
pipeline-image-without-arcs = { $count ->
    [one] { $count } forma lasciata come linee: i suoi archi arrivavano troppo vicino a un'altra forma.
   *[other] { $count } forme lasciate come linee: i loro archi arrivavano troppo vicino a un'altra forma.
}
pipeline-image-unsimplified = { $count ->
    [one] { $count } forma lasciata com'è stata vettorizzata: la levigatura la faceva incrociare.
   *[other] { $count } forme lasciate come sono state vettorizzate: la levigatura le faceva incrociare.
}
pipeline-no-text = non esiste il testo { $id }
pipeline-no-group = non c'è il gruppo { $id }
pipeline-group-imported = la forma { $shape } appartiene a un DXF o a un'immagine, che tiene insieme le sue forme: si raggruppano solo forme disegnate e testi
pipeline-group-no-name = un gruppo ha bisogno di un nome
pipeline-ungroup-cut-texts = l'operazione { $op } taglia il gruppo «{ $name }», che ha dei testi: prima scegli di nuovo le sue forme, o togli i testi dal gruppo
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text }: impossibile unire i contorni sovrapposti delle lettere: { $error }
pipeline-text-arc-long = la riga { $line } di { $text } è più lunga del suo cerchio ({ $round } di giro): aumenta il raggio, o riduci il testo
pipeline-text-arc-centre = la riga { $line } di { $text } raggiungerebbe il centro del suo cerchio: aumenta il raggio
pipeline-text-along-long = la riga { $line } di { $text } è lunga { $length }, più della forma che segue ({ $shape } lì): riduci il testo, o spostalo lungo la forma
pipeline-text-along-offset = la riga { $line } di { $text } è a { $offset } dalla forma che segue, e non resta alcuna linea dove la forma curva di più: riduci lo scostamento o l'interlinea
pipeline-text-along-tight = La riga { $line } di { $text } passa per una curva più stretta dell'altezza delle sue lettere (raggio { $radius }): lì le lettere si stringono e possono sovrapporsi.
pipeline-text-along-stays = { $text } mantiene le lettere dove sono; non può seguire la sua forma: { $why }
pipeline-text-along-let-go = { $text } non segue più la forma { $shape }, che non esiste più: è scritto dritto dove si trovava.
pipeline-shape-followed = ci sono testi lungo la forma { $id } ({ $texts }): aggiungi --straighten-texts per scriverli dritti dove sono, poi rimuoverla
pipeline-text-font-missing = Il font «{ $font }» non è su questo computer. { $text } mantiene le sue lettere e viene fresato così; per cambiarne le parole o la dimensione, scegli un altro font.
pipeline-text-no-font = Su questo computer non c'è nessun font «{ $font }». Integrati: { $fonts }; `chipload text fonts` elenca anche quelli del computer.
pipeline-text-moved = Spostato { $text }: { $count } { $count ->
    [one] lettera
   *[other] lettere
} così come sono (il suo font non è su questo computer)
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = Scritto { $text } in { $font }, alto { $height } ({ $width } × { $tall }): { $count ->
    [one] { $count } forma
   *[other] { $count } forme
} sul layer { $layer }.
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } non ha una lettera per "{ $missing }": esclusa.
pipeline-text-missing-arabic = { $font } non ha lettere arabe: «{ $missing }» omesso. Scegli Noto Naskh Arabic o Noto Kufi Arabic.
pipeline-text-dropped = { $count ->
    [one] { $count } contorno troppo piccolo da tagliare escluso.
   *[other] { $count } contorni troppo piccoli da tagliare esclusi.
}

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = il progetto non ha l'utensile { $tool }; copiane uno dalla tua libreria con `tool use`
pipeline-no-tool = il progetto non ha l'utensile { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = non esiste la lavorazione { $number }; il progetto ne ha { $count }
pipeline-name-copy = { $name } (copia)
pipeline-op-move-same = la lavorazione { $number } è già lì
pipeline-op-board-surface = la spianatura di tutta la tavola appartiene al piazzamento e vi resta per prima
pipeline-tab-no-ring = la lavorazione { $number } non ha contorni entro un diametro utensile da { $at }; `chipload op tabs` elenca i suoi ponticelli
pipeline-tab-none-there = la lavorazione { $number } non ha ponticelli entro un diametro utensile da { $at }; `chipload op tabs` elenca i suoi ponticelli
pipeline-tab-no-tabs = la lavorazione { $number } non ha ponticelli: solo una contornatura con ponticelli ne ha da posizionare
pipeline-corner-none-there = la lavorazione { $number } non ha un angolo in { $at }; `chipload op corners` elenca i suoi angoli
pipeline-corner-not-profile-or-pocket = la lavorazione { $number } non ha angoli da scegliere: solo contornature e tasche hanno dogbone
pipeline-no-setup = nessun piazzamento { $id } nel progetto
pipeline-setup-name-empty = un piazzamento ha bisogno di un nome
pipeline-last-setup = un progetto ha bisogno di almeno un piazzamento
pipeline-setup-not-a-back = il piazzamento { $id } non è il retro di un altro: indica prima --back-of
pipeline-back-text = { $label } incide il testo { $text } sul retro: si legge giusto dal fronte, dove è disegnato, quindi sul retro si legge a specchio. Perché lì si legga giusto, esplodilo (text explode) e specchia le sue forme (shape mirror)
pipeline-mirrored-text = Il pezzo { $part } è specchiato: il suo testo { $text } si legge al contrario sul pannello, e giusto quando il pezzo è girato a faccia in giù
pipeline-surface-over-pins = { $label } spiana il retro sopra le spine, profondo { $depth }: affonda le spine almeno { $depth } sotto la faccia del retro, o la fresa le colpisce
pipeline-dowels-there = il fronte ha già fori per spina: lavorazione { $number }
pipeline-dowels-none = il fronte non ha fori per spina da togliere
pipeline-dowels-not-two = la lavorazione dei fori per spina taglia { $count } cerchi, e riposizionarli richiede i suoi due: toglili e aggiungili di nuovo
pipeline-dowels-missing = { $back } viene rimesso a posto con spine, e { $front } non ha fori per spina: aggiungili, o appoggia la tavola in un angolo di battuta
pipeline-dowels-no-shapes = sulla tavola non ci sono forme oltre cui mettere i fori per spina
pipeline-dowels-tight = solo { $room } tra i tagli e il bordo del grezzo sull'asse di ribaltamento, e un foro per spina ne richiede { $needed }: i fori vengono fatti lì comunque; spostali, o ingrandisci il grezzo o rimpicciolisci le spine, se non va bene
pipeline-dowels-broken = taglia un foro per spina dopo che è stato fatto, e la spina non starà salda: sposta il foro lungo l'asse di capovolgimento, lontano dai tagli
pipeline-name-dowels = Fori per spina
pipeline-setup-has-parts = il piazzamento { $name } ha { $count } pezzo/i; spostali prima in un altro piazzamento o rimuovili insieme
pipeline-no-setup-cut = nessun piazzamento è attivo con qualcosa da lavorare
pipeline-not-a-pocket = la lavorazione { $number } non è una tasca; solo le tasche fanno ripresa dei residui
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = lavorazione { $number }: { $reason }
pipeline-rest-dogbones = ha dei dogbone, e dogbone e ripresa dei residui non si possono ancora combinare; gli angoli dogbone non richiedono ripresa
pipeline-rest-not-endmill = l'utensile { $tool } non è una fresa
pipeline-not-a-vcarve = la lavorazione { $number } non è un'incisione a V; solo le incisioni a V hanno una passata di fondo
pipeline-not-a-relief = la lavorazione { $number } non è un rilievo; solo i rilievi hanno una passata di sgrossatura
pipeline-floor-not-endmill = l'utensile { $tool } non è una fresa; una passata di fondo taglia con una fresa
pipeline-rest-before-not-endmill = l'utensile { $tool } che la precede non è una fresa
pipeline-rest-not-smaller = l'utensile { $tool } ({ $diameter }) non è più piccolo dell'utensile { $before } ({ $before_diameter }) che lo precede
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = il progetto ha { $count } DXF ({ $dxfs }): indica quale aggiornare
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = il progetto non ha una fresa: una spianatura ne richiede una (copiane una con `tool use`)
pipeline-setup-no-parts = Il piazzamento non ha un pezzo in cui mettere la spianatura: aggiungi prima un pezzo
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = l'utensile { $tool } è di tipo { $type }; una spianatura richiede una fresa

## Errors: drawn shapes

pipeline-shape-not-drawable = si possono disegnare solo cerchi, rettangoli e polilinee
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = la forma { $id } è di tipo { $kind }; il suo tipo non può cambiare
pipeline-no-shapes-given = nessuna forma indicata
pipeline-shape-twice = la forma { $id } è indicata due volte
pipeline-no-shape = non esiste la forma { $id }
pipeline-shape-imported-copy = la forma { $id } è stata importata dal DXF; solo le forme disegnate si possono copiare o specchiare
pipeline-shapes-no-extent = le forme non hanno estensione
pipeline-shapes-no-item = la libreria di forme non ha «{ $name }»
pipeline-shapes-file-empty = «{ $name }» non contiene forme
pipeline-shapes-nothing-to-save = seleziona forme o testi da salvare
pipeline-shapes-exists = la libreria di forme ha già «{ $name }»
pipeline-shapes-flat = le forme non hanno larghezza o altezza per la scala
pipeline-shapes-group-exists = la libreria di forme ha già un gruppo «{ $name }»
pipeline-shapes-no-group = la libreria di forme non ha un gruppo «{ $name }»
pipeline-shapes-group-not-empty = il gruppo «{ $name }» non è vuoto: prima sposta o elimina ciò che contiene
pipeline-shapes-file-error = { $path }: { $error }
pipeline-shape-imported-transform = la forma { $id } non è una forma disegnata: solo le forme disegnate si possono spostare, ruotare o scalare (esplodi prima il suo DXF)
pipeline-reference-points = i due punti sono troppo vicini per misurare una lunghezza tra loro
pipeline-reference-length = la nuova lunghezza deve essere maggiore di 0, trovato { $got }
pipeline-stretch-size = la dimensione deve essere maggiore di 0, trovato { $got }
pipeline-stretch-flat = le forme non hanno estensione in quel verso da stirare
pipeline-construction-imported = la forma { $id } non è una forma disegnata: solo le forme disegnate possono essere geometria di costruzione (esplodi prima il suo DXF)
pipeline-construction-used = { $label } indica geometria di costruzione, che non viene mai lavorata: non può essere eseguita finché non lavora altre forme.
pipeline-transform-not-numbers = spostamento, rotazione e centro devono essere numeri
pipeline-shapes-copy-imported = si possono copiare solo le forme disegnate, non quelle importate
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = la forma { $id } è stata importata dal DXF e non si può cambiare qui; cambia il disegno e usa Aggiorna disegno da DXF

## Errors: parts and instances

pipeline-no-part = Nessun pezzo { $id } nel progetto
# $id is an instance's number in the part (2 on).
pipeline-no-instance = Il pezzo «{ $part }» non ha l'istanza { $id }
pipeline-part-name-empty = Il nome di un pezzo non può essere vuoto
pipeline-part-name-taken = Un altro pezzo si chiama "{ $name }"
pipeline-last-part = Un progetto richiede almeno un pezzo: questo è l'ultimo
pipeline-part-has-operations = Il pezzo { $name } ha { $count ->
    [one] { $count } lavorazione: spostala prima in un altro pezzo, o rimuovila insieme a esso
   *[other] { $count } lavorazioni: spostale prima in un altro pezzo, o rimuovile insieme a esso
}
pipeline-part-no-operation = Nessuna lavorazione { $number } nel progetto
pipeline-part-cuts-nothing = Il pezzo non taglia nulla
pipeline-copies-gap = La distanza deve essere 0 o più, trovato { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = la dimensione della cella deve essere tra { $min } e { $max }, trovato { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = una cella da { $cell } dà { $cells } celle per questo grezzo, più di { $most }; usa una cella più grande
pipeline-simulate-stock-too-large = il grezzo è troppo grande da simulare con celle da { $cell } (più di { $most } celle)
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG: { $error }

## Post-processors

pipeline-post-no-settings = nessuna cartella impostazioni, quindi nessun post "{ $name }"
pipeline-post-no-folder = Nessun post-processore "{ $name }": non è integrato e non c'è una cartella posts
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = nessuna cartella posts
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = Nome: { $name }
pipeline-post-controllers = Per: { $controllers }
pipeline-post-builtin = Integrato
pipeline-post-yours = Tuo
pipeline-post-settings = Impostazioni: { $path }
pipeline-post-template = Template: { $path }
pipeline-post-extension = Estensione file: { $extension }
pipeline-post-decimals = Decimali: { $mm } (mm), { $inch } (inch)
pipeline-post-units-list = Unità G-code: { $units }
pipeline-post-arcs = Archi: { $arcs ->
    [arcs] G2/G3
   *[lines] come brevi linee (G1)
}
pipeline-post-tool-changes = Più utensili: { $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = Sosta del mandrino: { $seconds } s
pipeline-post-no-dwell = Sosta del mandrino: nessuna

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error } (uso i valori predefiniti integrati)
pipeline-library-no-profile = nessun profilo macchina di nome "{ $name }"
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = macchina: { $name } ({ $how ->
    [default] profilo predefinito
   *[profile] profilo
})
pipeline-library-tool = utensile { $tool }: { $name } (utensile predefinito)
pipeline-library-material = materiale: { $name } (materiale predefinito)
pipeline-library-thickness = spessore del grezzo: { $thickness } (predefinito)
pipeline-library-no-tool = nessun utensile di nome "{ $name }" nella libreria utensili
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = utensile { $tool }: { $name }
pipeline-start-no-tools = nessun utensile: aggiungine uno in Utensili prima di generare
pipeline-start-material = materiale: { $name }
pipeline-start-thickness = spessore del grezzo: { $thickness }
pipeline-start-board-fit = pannello: adattato attorno al disegno, margine { $margin }
pipeline-start-board-size = pannello: { $x } × { $y }, centrato sul disegno
# $where is "top" or "bottom".
pipeline-start-z-zero = zero Z: { $where ->
    [bottom] il piano di sacrificio (il lato inferiore)
   *[top] il lato superiore del pannello
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = post-processore "{ $name }": { $error }
pipeline-library-unknown-post = Macchina "{ $name }": questo Chipload non ha il post-processore "{ $post }"; i progetti che la usano non possono generare G-code finché non lo avrà
pipeline-material-chosen = Materiale: { $name }
pipeline-material-none = Materiale { $name } non più scelto; gli avanzamenti restano come sono
pipeline-material-op-set = Operazione { $op } ({ $name }): avanzamenti da { $material }
pipeline-material-tool-speed = L'utensile { $tool } gira a { $rpm } rpm, come indica { $material }
pipeline-material-op-kept = Operazione { $op } ({ $name }): l'utensile { $tool } non ha valori per { $material }; i suoi avanzamenti non cambiano
pipeline-material-tool-not-in-library = L'utensile { $tool } non è nella tua libreria utensili: salvalo prima lì (tool save), poi i suoi valori potranno stare in un materiale

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = Impossibile scrivere la copia di recupero { $path }: { $reason }
pipeline-recovery-locked = già bloccata

## Dragging a picture's or text's box

pipeline-box-turn-centre = la maniglia di rotazione è sul centro
pipeline-box-no-size = il riquadro non ha dimensione
# $min is the smallest size, a length.
pipeline-box-too-small = non può essere più piccolo di { $min }
pipeline-box-no-corner = un riquadro non ha l'angolo { $corner }

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name } (utensile { $tool }, lavorazioni { $operations })

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = { $kind } { $id } "{ $name }" esploso in { $count } { $count ->
    [one] forma disegnata
   *[other] forme disegnate
}. Il progetto non conosce più il file { $kind }.
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = { $count ->
    [one] La forma { $shapes } era in pezzi che non si toccano: ora ogni pezzo è una forma.
   *[other] Le forme { $shapes } erano in pezzi che non si toccano: ora ogni pezzo è una forma.
}
pipeline-explode-circle-start = { $count ->
    [one] Il cerchio { $shapes } ora inizia dal suo punto più a destra, in senso antiorario, come i cerchi disegnati: il suo taglio può iniziare altrove.
   *[other] I cerchi { $shapes } ora iniziano dal loro punto più a destra, in senso antiorario, come i cerchi disegnati: i loro tagli possono iniziare altrove.
}
pipeline-explode-dropped = { $count ->
    [one] La forma { $shapes } aveva solo segmenti più corti di { $tolerance } ed è stata eliminata.
   *[other] Le forme { $shapes } avevano solo segmenti più corti di { $tolerance } e sono state eliminate.
}
pipeline-explode-twins = { $count ->
    [one] La forma { $shapes } era disegnata due volte, sopra un'altra sul suo layer, ed è stata eliminata.
   *[other] Le forme { $shapes } erano disegnate due volte, sopra altre sui loro layer, e sono state eliminate.
}
# $label is an operation's label.
pipeline-explode-selects = { $label } ora seleziona le forme { $shapes }.
pipeline-explode-no-dxf = il progetto non ha un DXF da esplodere
pipeline-explode-which-dxf = il progetto ha { $count } DXF ({ $dxfs }): indica quale esplodere
pipeline-image-exploded = Immagine { $id } "{ $name }" esplosa in { $count } { $count ->
    [one] forma disegnata
   *[other] forme disegnate
}. L'immagine non è più nel progetto: non può essere vettorizzata di nuovo.
pipeline-text-exploded = Testo { $id } { $name } esploso in { $count } { $count ->
    [one] forma disegnata
   *[other] forme disegnate
}. Le sue parole non possono più essere modificate.
pipeline-explode-no-image = il progetto non ha un'immagine da esplodere
pipeline-explode-background = l'immagine { $id } è uno sfondo, non vettorizzata: non ha forme da esplodere
pipeline-explode-which-image = il progetto ha { $count } immagini ({ $images }): indica quale esplodere
pipeline-explode-no-text = il progetto non ha un testo da esplodere
pipeline-explode-which-text = il progetto ha { $count } testi ({ $texts }): indica quale esplodere
pipeline-join-gap-range = La distanza deve essere da { $least } a { $most }, trovato { $got }.
pipeline-join-imported = La forma S{ $id } viene da un DXF: esplodi prima il DXF.
pipeline-join-none = Nessun estremo unito (distanza { $gap }).
pipeline-joined = Unite { $pieces } forme in { $count }, { $closed } delle quali chiuse; distanza più larga chiusa { $widest }.
pipeline-joined-touching = Unite { $pieces } forme in { $count }, { $closed } delle quali chiuse; i loro estremi si toccavano.
pipeline-join-open = { $count } { $count ->
    [one] estremo resta aperto
   *[other] estremi restano aperti
}.
# $at a point, $nearest a length.
pipeline-join-open-end = L'estremo in { $at }: l'altro estremo più vicino è a { $nearest }.
pipeline-join-open-alone = L'estremo in { $at }: nessun altro estremo sul suo layer.
pipeline-join-branch = Tre o più estremi si incontrano in { $at }: lì non sono stati uniti.
pipeline-join-converted = { $count ->
    [one] La spline { $ids } è entrata come le linee e gli archi con cui viene tagliata.
   *[other] Le spline { $ids } sono entrate come le linee e gli archi con cui vengono tagliate.
}
pipeline-join-curve-moved = La curva si è spostata fino a { $moved } vicino alle giunzioni: una spline unica per gli stessi punti è liscia dove si incontravano. Ctrl+Z annulla.
pipeline-edit-imported = S{ $id } viene da un DXF, un'immagine o un testo: esplodi il DXF, o disegna la forma, per modificarla
pipeline-offset-distance = l'offset deve essere maggiore di 0, ricevuto { $got }
pipeline-offset-vanishes = di S{ $id } non resta nulla a { $distance } verso l'interno
pipeline-offset-side = S{ $id } è { $closed ->
    [closed] chiusa: fai l'offset all'esterno o all'interno
   *[open] aperta: fai l'offset a sinistra o a destra
}
pipeline-offset-failed = non è stato possibile fare l'offset di S{ $id }: { $why }
pipeline-new-shapes-cut = { $count ->
    [one] La nuova forma è
   *[other] Le { $count } nuove forme sono
} sul layer { $layer }, che { $ops ->
    [one] l'operazione { $operations } taglia
   *[other] le operazioni { $operations } tagliano
}.
pipeline-corner-none = S{ $id } non ha angoli da raccordare o smussare
pipeline-corner-not = l'angolo { $corner } di S{ $id } non è tra due lati diritti
pipeline-corner-straight = S{ $id } prosegue diritta in { $corner }: non c'è un angolo
pipeline-corner-too-large = è troppo grande per i lati di S{ $id }: al massimo { $most }
pipeline-cove-too-large = il guscio è troppo grande per i lati di S{ $id }: al massimo { $most } di profondità
pipeline-cove-beside-arc = l'angolo { $corner } di S{ $id } è accanto a un arco: un guscio richiede due lati dritti
pipeline-corner-size = il raggio o la distanza deve essere maggiore di 0
pipeline-between-same = scegli due forme diverse da unire
pipeline-between-kind = S{ $id } non è una polilinea, linea o arco disegnato aperto: solo questi si uniscono a un'altra forma con un raccordo o uno smusso
pipeline-between-cove = un guscio (un raggio negativo) si fa a un angolo di una forma: tra due forme, indica un raggio di 0 o più
pipeline-between-none = nessun raccordo di { $radius } sta tra S{ $a } e S{ $b } sulle parti tenute
pipeline-between-too-large = nessun raccordo di { $radius } sta tra S{ $a } e S{ $b } sulle parti tenute: al massimo { $most }
pipeline-between-chamfer-large = uno smusso di { $distance } richiede più di S{ $a } o S{ $b } di quanto abbiano le parti tenute
pipeline-between-parallel = S{ $a } e S{ $b } sono parallele dove scelte: tra loro non c'è un angolo
pipeline-between-middle = il raccordo richiederebbe più lungo un lato centrale di S{ $id }; si allunga solo un lato d'estremità
pipeline-between-turn = l'arco di S{ $id } dovrebbe crescere di un giro intero
pipeline-between-chamfer-arc = uno smusso tra forme unisce due linee, e il lato scelto su S{ $id } è un arco
pipeline-between-keep = indica --keep due volte: un punto vicino alla parte di ciascuna forma da tenere
pipeline-trim-nothing-crosses = lì niente incrocia S{ $id } (una forma chiusa ne richiede due): eliminala invece
pipeline-trim-everything = tagliare S{ $id } lì non ne lascerebbe nulla: eliminala invece
pipeline-extend-not-straight = solo un'estremità diritta di S{ $id } si può allungare
pipeline-extend-nothing-ahead = non c'è nulla davanti a quell'estremità di S{ $id }
pipeline-extend-closed = S{ $id } è chiusa: non ha estremità da allungare
pipeline-break-at-end = è un'estremità di S{ $id }: non c'è nulla da spezzare
pipeline-segment-not-polyline = S{ $id } non è una polilinea: convertila prima (clic destro, Converti in polilinea)
pipeline-segment-none = S{ $id } ha { $count } segmenti, non il segmento { $segment }
pipeline-segment-only = S{ $id } ha un solo segmento: elimina invece la forma
pipeline-segment-new-piece = S{ $new } è il nuovo pezzo di S{ $id }: aggiungilo alle operazioni che nominano S{ $id }, così viene tagliato anch'esso
pipeline-combine-two = per combinare servono due forme o più
pipeline-combine-open = S{ $id } è aperta: si possono combinare solo forme chiuse
pipeline-combine-empty = { $op ->
    [subtract] di S{ $id } non resta nulla: le altre forme la coprono tutta
   *[other] le forme non hanno nessuna parte in comune: non resta nulla
}
pipeline-combine-failed = non è stato possibile combinare le forme: { $why }
pipeline-array-count = una serie ha da 2 a { $most } forme compreso l'originale, trovato { $got }
pipeline-array-spacing = le copie si sovrapporrebbero: dai una spaziatura diversa da 0 dove c'è più di una colonna o riga
pipeline-array-angle = l'angolo deve essere maggiore di 0 e al massimo 360 gradi, trovato { $got }
pipeline-align-two = per allineare servono due forme o più, oppure il grezzo come riferimento
pipeline-distribute-three = per distribuire servono tre forme o più
pipeline-shape-gone = S{ $id } non esiste più: { $ops ->
    [one] l'operazione { $operations } la usava; scegli di nuovo la sua geometria
   *[other] le operazioni { $operations } la usavano; scegli di nuovo la loro geometria
}.

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = non c'è nulla da esportare: lì non è mostrata nessuna forma
pipeline-export-no-layer = il disegno non ha il layer { $layer }
pipeline-export-unverified = il DXF non è stato scritto: S{ $id } non è stata riletta uguale ({ $why })
pipeline-export-summary = { $count ->
    [one] 1 entità
   *[other] { $count } entità
} su { $layers ->
    [one] 1 layer
   *[other] { $layers } layer
}, in { $units ->
    [inch] pollici
   *[mm] mm
}.
pipeline-export-renamed = Il layer { $from } si chiama { $to } nel DXF: un nome di layer DXF non può contenere alcuni dei suoi caratteri.

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = una cornice ha al massimo { $most } bordi, ricevuto { $got }
pipeline-frame-gap = la distanza tra i bordi deve essere maggiore di 0, ricevuto { $got }
pipeline-frame-margin = il margine deve essere 0 o più, ricevuto { $got }
pipeline-frame-nothing = non c'è niente da incorniciare: nessuna di queste forme è nel disegno
pipeline-frame-size = larghezza e altezza di una cornice devono essere maggiori di 0
pipeline-frame-r = la dimensione degli angoli di questa cornice è al massimo { $largest }
pipeline-frame-no-fit = nessuna cornice di questo tipo sta attorno a queste forme
pipeline-frame-borders-fit = { $count ->
    [one] un bordo a { $gap } verso l'interno non sta in questa cornice
   *[other] { $count } bordi distanti { $gap } non stanno in questa cornice
}
pipeline-frame-border-width = la larghezza della scanalatura di un bordo deve essere 0 o più, trovato { $got }
pipeline-frame-double-width = un bordo doppio ha bisogno della larghezza della scanalatura: le sue due linee distano il doppio
pipeline-frame-border-corners = solo i bordi di una cornice rettangolare possono avere angoli propri
pipeline-frame-edited = La cornice S{ $id } è stata modificata a mano, quindi non segue più ciò che circonda.
pipeline-frame-lost = La cornice S{ $id } ha perso la sua forma S{ $shape }, quindi non segue più ciò che circonda.
pipeline-frame-follows-nothing = Ciò che la cornice S{ $id } circondava non c'è più; resta dov'è e non segue nulla.
pipeline-frame-follows-not = La cornice S{ $id } non si può ridisegnare attorno a ciò che circonda ({ $why }); resta com'era e non segue nulla.
pipeline-frame-not-live = la forma { $id } non fa parte di una cornice che segue ciò che circonda
pipeline-frame-size-follows = la cornice S{ $id } prende la sua misura da ciò che circonda: cambia invece il suo margine
pipeline-library-converted = La tua libreria è stata aggiornata: i valori dei materiali sono ora nei dati di taglio degli utensili (i vecchi file restano come .bak).

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = Contornatura { $number }
pipeline-name-pocket = Tasca { $number }
pipeline-name-vcarve = Incisione a V { $number }
pipeline-name-path = Segui percorso { $number }
pipeline-name-chamfer = Smusso { $number }
pipeline-name-flute = Scanalatura { $number }
pipeline-name-pattern = Motivo { $number }
pipeline-name-prism = Prisma { $number }
pipeline-name-moulding = Modanatura { $number }
pipeline-name-holes = Fori { $number }
pipeline-name-surface = Spianatura { $number }
pipeline-name-relief = Rilievo { $number }
pipeline-name-inlay-pocket = Tasca d’intarsio
pipeline-name-inlay-plug = Tassello d’intarsio
pipeline-name-sign-letters = Lettere
pipeline-name-sign-carving = Intaglio
pipeline-name-sign-background = Sfondo
pipeline-name-sign-borders = Bordi
pipeline-name-sign-edge = Smusso del bordo
pipeline-name-sign-cut-out = Taglio
pipeline-name-sign = Insegna
pipeline-sign-raised-imported = un'insegna in rilievo attorno alle forme di un'immagine o di un DXF non si può ancora fare: la sua tasca di sfondo ne ha bisogno nel gruppo dell'insegna, che accetta solo forme disegnate e testi
pipeline-sign-round-oval = le parole in tondo vanno con la cornice rotonda, con parole nuove: scegli la cornice ovale
pipeline-sign-size = la dimensione di un'insegna deve essere maggiore di 0 in entrambi i versi, trovato { $width } × { $height }
pipeline-sign-size-small = il testo non entra in un'insegna di { $width } × { $height }, nemmeno alto 1 mm: ingrandiscila, o togli bordi o margine
pipeline-sign-round-size = il testo in tondo richiede una cornice rotonda: dai la stessa larghezza e altezza
pipeline-sign-single-line-style = un font a tratto singolo si incide lungo i suoi tratti: scegli lo stile inciso, o un font a contorno per un'insegna in rilievo o intarsiata
pipeline-sign-engrave-depth = la profondità d'incisione deve essere maggiore di 0, trovato { $got }
pipeline-sign-list-empty = la lista non ha insegne: un'insegna per riga
pipeline-sign-list-long = la lista ha { $count } insegne; al massimo { $most } alla volta
pipeline-sign-list-gap = lo spazio tra le insegne deve essere 0 o più, trovato { $got }
pipeline-sign-list-inlay = una lista di insegne è incisa o in rilievo; le insegne intarsiate si fanno una alla volta, ogni tassello in una tavola sua
pipeline-sign-list-board = { $count } insegne richiedono una tavola di { $width } × { $height }: adatta la tavola alle insegne, o ingrandiscila
pipeline-sign-list-layer-letters = { $name } lettere
pipeline-sign-list-layer-borders = { $name } bordi
pipeline-sign-list-layer-outline = { $name } contorno
pipeline-sign-words = un'insegna ha bisogno di qualche parola
pipeline-sign-vbit = l'utensile { $tool } non è una fresa a V con il suo angolo: le lettere e le scanalature di un'insegna si tagliano con una
pipeline-sign-end-mill = l'utensile { $tool } non è una fresa cilindrica: un'insegna si ritaglia con una
pipeline-sign-border-width = i bordi di un'insegna hanno bisogno della larghezza della scanalatura, più di 0, trovato { $got }
pipeline-sign-raised-border = un'insegna in rilievo ha bisogno di un bordo: lo sfondo si svuota dentro quello più interno
pipeline-sign-relief = la profondità dello sfondo deve essere più di 0, trovato { $got }
pipeline-sign-edge = la larghezza dello smusso del bordo deve essere più di 0, trovato { $got }
pipeline-sign-board = lo spessore della tavola deve essere più di 0 e il suo margine 0 o più
pipeline-sign-groove-wide = una scanalatura larga { $width } è più larga di quanto la fresa a V { $tool } possa tagliare
pipeline-sign-edge-wide = uno smusso largo { $width } è più di quanto la fresa a V { $tool } possa tagliare: al massimo { $widest }
pipeline-setup-inlay-plug = Tavola del tassello
pipeline-inlay-vbit = un intarsio si intaglia a V: l’utensile { $tool } deve essere una fresa a V con un angolo
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name } (fori)
pipeline-name-outline-of = { $name } (contorno esterno)
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } e { $outline } selezionano le loro forme una per una: le forme aggiunte in seguito al disegno non vengono lavorate da esse
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = lo stile «{ $style }» lavora con «{ $tool }», che non è nella tua libreria: scegli un altro utensile per lo stile
pipeline-style-tool-unknown = lo stile nomina l'utensile { $tool }, che non è né nella tua libreria né tra i suoi utensili

pipeline-no-model = nessun modello { $id } nel progetto
pipeline-model-unreadable = il modello non si può leggere
pipeline-model-unreadable-data = il file del modello { $id } non si può leggere dal progetto: { $error }
pipeline-model-no-width = il modello { $id } non ha larghezza con questo asse in alto: scegli un altro asse
pipeline-model-nothing-kept = non resta nulla del modello { $id } sopra il suo livello di taglio: tienine di più
pipeline-model-no-outline = il contorno del modello non si può disegnare
pipeline-model-read-binary = Modello { $id }: { $count } triangoli (STL binario), { $x } × { $y } × { $z } letto in { $units }
pipeline-model-read-picture = Modello { $id }: un'immagine di { $width } × { $height } pixel, letta come mappa di profondità (bianco in alto)
pipeline-model-read-inflated = Modello { $id }: un'immagine di { $width } × { $height } pixel, le sue forme gonfiate
pipeline-model-not-picture = le impostazioni della mappa di profondità sono per un'immagine, e questo file è un STL
pipeline-model-read-text = Modello { $id }: { $count } triangoli (STL di testo), { $x } × { $y } × { $z } letto in { $units }
pipeline-model-dropped = { $count } triangoli senza area sono stati tralasciati
pipeline-model-open = la superficie ha { $count } spigoli aperti: l'utensile cade da ogni buco fino al fondo del rilievo
pipeline-model-large = il modello è di { $bytes } byte ed è conservato nel progetto: il progetto cresce di altrettanto
pipeline-model-placed = Modello { $id } sul grezzo: { $x } × { $y }, profondo { $z }; contorno in { $outlines } forme

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = l'utensile { $tool } non è una fresa sferica né una fresa cilindrica con raggio di spigolo: un rilievo si finisce con una di queste
pipeline-relief-needs-end-mill = uno sfondo o un taglio richiede una fresa piatta: indicane una, o una per sgrossare
pipeline-relief-end-mill = l'utensile { $tool } non è una fresa piatta: lo sfondo o il taglio si fa con una
pipeline-relief-margin = il margine dello sfondo deve essere maggiore di 0 e il raggio degli angoli non sotto 0, ricevuto { $margin }
pipeline-relief-sink = la profondità iniziale del rilievo sotto la superficie della tavola deve essere 0 o più, ottenuto { $got }
pipeline-relief-nothing = niente da cui fare il rilievo
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = stile «{ $style }» sul layer { $layer }: { $operations }
pipeline-rule-skipped = layer { $layer } saltato per lo stile «{ $style }»: un’operazione lo lavora già
pipeline-rule-failed = stile «{ $style }» non usato sul layer { $layer }: { $reason }
pipeline-rule-unmatched = nessuna regola di layer corrisponde ai layer { $layers }
pipeline-rule-none = nessuno stile ha una regola di layer: dai prima un modello di layer a uno stile
pipeline-pieces-zero-off = tassello { $piece }: lo zero pezzo è fuori dalla sua tavola, quindi il suo zero è l’angolo in basso a sinistra della tavola
pipeline-pieces-empty = il tassello { $piece } non ha niente da lavorare
pipeline-pieces-no-such = non c’è nessun tassello { $piece }
pipeline-pieces-split = { $label } è diviso a una giunta del tassello { $piece }: la fresa entra nel taglio lì
pipeline-pieces-board-larger = il tassello { $piece } richiede una tavola di { $x } × { $y }, più grande delle tavole di { $board_x } × { $board_y }
pipeline-pieces-none = il piazzamento non si lavora a tasselli

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = Un piazzamento tagliato in tasselli non si può annidare: i suoi tasselli non accettano istanze
pipeline-nest-two-sided = Un piazzamento a due facce non si può ancora annidare: i pezzi del retro sono posti secondo quelli del fronte e resterebbero indietro
pipeline-nest-no-parts = Il piazzamento non ha nessun pezzo attivo da annidare
pipeline-nest-needs-board = La tavola segue il disegno; annidare richiede una tavola di misura fissa: indicane la misura (--board 1220x610)
pipeline-nest-no-room = Sulla tavola non resta spazio per annidare: un margine di { $margin } non lascia nulla
pipeline-nest-count = { $part } si taglia almeno una volta: disattiva invece il pezzo
pipeline-nest-not-verified = L’annidamento non ha superato i controlli, un difetto dell’annidamento, e nulla è stato cambiato: { $reason }
pipeline-nest-surface-travel = La spianatura della tavola arriva a { $reach } lungo { $axis }, oltre la corsa della macchina di { $travel }: riduci la tavola o disattiva la spianatura
pipeline-nest-board-fails = La tavola non supera i controlli prima che sia posizionato alcun pezzo, quindi non è stato annidato nulla: { $reason }
pipeline-nest-done = { $placed } su { $count } posizionati, in { $width } × { $height } della tavola di { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = Nessun annidamento migliore trovato; la tavola resta com’era.
pipeline-nest-unplaced = { $part }, istanza { $instance } è più grande di un pannello vuoto: disattivata
pipeline-nest-all-summary = Tutti i piazzamenti annidati di nuovo: { $placed } posizionate, pannelli usati: { $boards }
pipeline-nest-all-unchanged = Tutti i piazzamenti annidati di nuovo: nessun annidamento migliore trovato; i pannelli restano come erano.
pipeline-nest-all-board = { $board }: { $count } posizionate
pipeline-nest-all-board-made = { $board }, un pannello nuovo: { $count } posizionate
pipeline-nest-all-empty = { $board } ora è vuoto: non vi si taglia niente
pipeline-nest-all-none = nessun piazzamento si può annidare: ognuno è un retro, ne ha uno, è tagliato a pezzi o segue il disegno
pipeline-nest-overflow = { $count } in più su { $board }
pipeline-nest-overflow-made = { $count } in più su { $board }, un nuovo grezzo come il primo
pipeline-nest-board-fixed = La tavola seguiva il disegno; ora misura { $width } × { $height }, con l’angolo nell’origine del disegno
pipeline-nest-travel = La tavola misura { $board } in { $axis }, la macchina corre { $travel }: se ne usa solo quella parte

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = qualsiasi grezzo
pipeline-part-stock-moved = { $part } si taglia da { $stock }: { $board }
pipeline-part-stock-made = Creato { $board } ({ $stock }) per { $part }
pipeline-part-stock-nowhere = Il pezzo { $id } non ha un piazzamento del suo grezzo in cui andare: non ne chiede o è già su uno
pipeline-part-wrong-stock = { $part } va tagliato da { $wants }, ma questo grezzo è { $board }
pipeline-mirror-line = l'asse di simmetria richiede due punti diversi
pipeline-mirror-joined = { $count ->
    [one] 1 metà è stata unita
   *[other] { $count } metà sono state unite
} alla sua immagine speculare in una forma chiusa
pipeline-layer-empty = un layer ha bisogno di un nome
pipeline-points-already = S{ $id } ha già punti da modificare: selezionala e trascinali, o usa il suo modulo

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } non è una spline aperta: solo una spline aperta ha estremi a cui dare una direzione
pipeline-along-nothing = Niente finisce nel { $end ->
    [start] primo
   *[end] ultimo
} punto di S{ $id } da seguire: una linea, un arco, una polilinea o una spline deve finire esattamente lì
pipeline-along-several = { $count } forme finiscono nel { $end ->
    [start] primo
   *[end] ultimo
} punto di S{ $id }: quale seguire sarebbe un'ipotesi; scrivi invece l'angolo
