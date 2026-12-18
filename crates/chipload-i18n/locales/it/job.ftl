# Messages of the project model (crates/chipload-job): what is wrong with a project's
# values. Each problem is shown under its field in the app, and on the command line
# after its place in the project file, as "operations.1.feed: must be greater than 0".
# Places ($path, $at) are written as in the project file and never translated. So are
# words in the texts that name fields of the project file (end_depth, next_shape_id,
# drawing.images, …): they are written in the file that way.
# Every $got is the value found; a length, feed or angle argument brings its own unit
# ("12.5 mm", "1200 mm/min") unless its comment says otherwise.

## Places and names

# A problem after its place.
job-problem-at = { $path }: { $problem }
# A problem of an operation after its label ("Operation 3 (Outline): …").
job-operation-problem = { $label }: { $problem }
# A shape's problem: $at is its place (drawing.shapes.4), $id its number (S7), $problem
# the problem with its field ("radius: must be …").
job-shape-problem = { $at } (S{ $id }).{ $problem }
# Operations by their number, and with the name the user gave them.
job-operation-label = Lavorazione { $number }
job-operation-label-named = Lavorazione { $number } ({ $name })
# A rest pass of a pocket: $number is the pocket's and the pass's, as "3.1".
job-operation-label-rest = Lavorazione { $number } (ripresa)
job-operation-label-named-rest = Lavorazione { $number } ({ $name }, ripresa)
job-operation-label-floor = Lavorazione { $number } (fondo)
job-operation-label-named-floor = Lavorazione { $number } ({ $name }, fondo)
job-operation-label-roughing = Lavorazione { $number } (sgrossatura)
job-operation-label-named-roughing = Lavorazione { $number } ({ $name }, sgrossatura)
job-operation-label-smoothing = Lavorazione { $number } (lisciatura)
job-operation-label-named-smoothing = Lavorazione { $number } ({ $name }, lisciatura)
# The kinds of tools, alone and with their article, inside other messages.
job-tool-type = { $type ->
    [drill] punta
    [ballnose] fresa sferica
    [vbit] fresa a V
   *[endmill] fresa
}
job-tool-type-article = { $type ->
    [drill] una punta
    [ballnose] una fresa sferica
    [vbit] una fresa a V
   *[endmill] una fresa
}

## Rules for any value

job-must-be-positive = deve essere maggiore di 0, trovato { $got }
job-must-be-positive-number = deve essere un numero positivo, trovato { $got }
job-vcarve-passes = deve essere un numero intero da 1 a { $most }, trovato { $got }
job-vcarve-step-down = deve essere almeno { $least }, cioè al massimo { $most } passate, trovato { $got }
job-vcarve-ignore-kinks = deve essere da 0 a { $most } gradi, trovato { $got }
job-vcarve-plug-start = deve essere maggiore della profondità iniziale ({ $start }) e minore di quella finale ({ $end }), trovato { $got }
job-vcarve-plug-kinks = deve essere 0 per il tassello di un intarsio, perché combaci con la sua tasca in ogni angolo, trovato { $got }
job-must-be-more-than-0 = deve essere più di 0, trovato { $got }
job-must-be-0-or-more = deve essere 0 o più, trovato { $got }
job-pattern-between = l'angolo tra le due serie di linee deve essere maggiore di 0° e al massimo 90°, trovato { $got }°
job-through-stale = attraversa il grezzo, quindi finisce a { $depth }
job-stock-fit-needs-centred = un grezzo che si adatta al disegno deve essere centrato su di esso (stock.origin: drawing)
job-must-be-1-or-more = deve essere 1 o più
job-must-be-at-least-1 = deve essere almeno 1
job-must-not-be-empty = non deve essere vuoto
job-must-be-finite = deve essere finito
# $got is an angle in radians, without a unit.
job-must-be-finite-got = deve essere finito, trovato { $got }
# $got is a value that isn't a number (NaN, inf).
job-must-be-number = deve essere un numero, trovato { $got }
# Two lengths without their unit.
job-must-be-numbers = devono essere numeri, trovato ({ $x }, { $y })
job-xy-must-be-numbers = x e y devono essere numeri, trovato ({ $x }, { $y })
# $id is a number given to two things of the same kind.
job-id-twice = { $id } è usato due volte
job-frame-shape-twice = la forma { $id } appartiene a due cornici
# Unitless numbers.
job-more-than-0-at-most = deve essere più di 0 e al massimo { $most }, trovato { $got }
job-path-blend-range = deve essere da 0 a { $most }, trovato { $got }
job-rotation-range = deve essere almeno 0 e meno di 360 gradi, trovato { $got }
job-angle-below-180 = deve essere più di 0 e meno di 180 gradi, trovato { $got } gradi
job-ramp-angle-range = deve essere più di 0 e al massimo 30 gradi, trovato { $got } gradi
job-flank-angle-range = deve essere più di 0 e al massimo 90 gradi, trovato { $got } gradi

## Instances and grids of them

job-copies-per-side = deve essere da 1 a { $most }, trovato { $got }
job-copies-too-many = al massimo { $most } istanze in tutto, trovato { $got }
job-copies-pitch-zero = non deve essere 0 con più di una cella in quella direzione

## Pictures and texts

# A picture setting's range in pixels; numbers without unit.
job-image-range-px = deve essere da { $low } a { $high } px, trovato { $got } px
# A picture setting's range as an area in square millimetres; numbers without unit.
job-image-range-area = deve essere da { $low } a { $high } mm², trovato { $got } mm²
# A length's range: $low is a number alone, $high and $got have their unit.
job-image-range-length = deve essere da { $low } a { $high }, trovato { $got }
# "auto" is written in the project file as it is.
job-image-threshold = deve essere da 1 a 254 o "auto", trovato { $got }
job-image-missing = l'immagine manca
job-model-missing = manca il file del modello
job-model-keep = deve essere maggiore di 0 e al massimo 1 (la parte del modello tenuta dall'alto), ricevuto { $got }
job-model-picture-up = un modello da immagine si vede dall'alto: l'alto deve essere z
job-model-picture-range = deve essere tra { $low } e { $high }, è { $got }
job-text-empty = è vuoto: scrivi qualcosa da tagliare
job-text-height = deve essere più di 0 e al massimo { $most }, trovato { $got }
# $heights is a number of text heights, $most that as a length.
job-text-spacing = deve essere al massimo { $heights } altezze in entrambi i sensi ({ $most }), trovato { $got }
job-text-along-and-arc = segue insieme una forma e un arco: indicane solo uno
job-text-along-no-shape = non esiste una forma disegnata { $id } da seguire

## The drawing

# next_shape_id is a field of the project file.
job-shape-id-range = deve essere tra 1 e next_shape_id - 1 ({ $most }), trovato { $got }
# drawing.images, drawing.dxfs and drawing.texts are places in the project file; $id is
# a number.
job-no-image = nessuna immagine { $id } in drawing.images
job-image-untraced = l'immagine { $id } è uno sfondo e non ha forme
job-no-model = nessun modello { $id } in drawing.models
job-relief-stepover = deve essere al massimo { $most } dell'utensile, è { $got }
job-relief-allowance = deve essere 0 o più, è { $got }
job-relief-smoothing-alone = una passata di lisciatura segue la superficie in una volta, quindi le serve prima la passata di sgrossatura del rilievo, attiva; aggiungi o attiva la sgrossatura, oppure disattiva la lisciatura
job-relief-ramp = deve essere tra { $least }° e 90°, è { $got }°
job-relief-rim-corner = deve essere tra 0 e la larghezza del bordo ({ $width }), è { $got }
job-relief-rim-hull = deve essere tra 0 (il contorno così com'è) e 1 (il suo inviluppo convesso), è { $got }
job-no-dxf = nessun DXF { $id } in drawing.dxfs
job-no-text = nessun testo { $id } in drawing.texts
job-no-group = nessun gruppo { $id } in drawing.groups
job-group-empty = un gruppo contiene almeno una forma o un testo
job-group-not-drawn = la forma { $shape } non è disegnata: si raggruppano solo forme disegnate e testi
job-group-shape-twice = la forma { $shape } è in due gruppi
job-group-text-twice = il testo { $text } è in due gruppi
job-shape-one-source = una forma viene da una sola immagine, un solo DXF o un solo testo, non di più
job-path-no-segments = una forma richiede almeno un segmento
job-segment-not-finite = le coordinate devono essere finite e i raggi positivi
job-corner-radius-tiny = 0 per angoli vivi, o almeno { $least }, trovato { $got }
job-corner-radius-too-large = al massimo { $most }, metà del lato più corto, trovato { $got }
# $closed is "closed" or "open".
job-polyline-points = { $closed ->
    [closed] una polilinea chiusa
   *[open] una polilinea aperta
} richiede almeno { $least } punti, trovato { $got }
# $tolerance is a length.
job-point-on-previous = coincide con il punto precedente (più vicino di { $tolerance })
job-bulges-count = uno per segmento, { $wanted } per questa polilinea, trovato { $got }
job-bulge-range = deve essere tra -1 e 1 (al massimo mezzo cerchio), trovato { $got }

## Machine and tools

# Two lengths without their unit.
job-work-zero-not-finite = x e y devono essere finiti, trovato { $x }, { $y }
job-tip-diameter = deve essere 0 o più e minore del diametro ({ $diameter }), trovato { $got }
job-tapered-ball-needs-tip = una fresa sferica conica ha bisogno del diametro della sfera in punta (tip_diameter)
job-tool-corner-radius-too-large = deve essere minore di metà del diametro ({ $diameter }), trovato { $got }: un utensile arrotondato a metà del diametro è una fresa sferica, scegli Fresa sferica come tipo
job-tool-corner-radius-endmill-only = solo una fresa cilindrica ha un raggio di spigolo

## Parts

job-no-parts = un progetto richiede almeno un pezzo
job-no-setups = il progetto non ha alcun piazzamento; ne serve almeno uno
job-setup-twice = l'id di piazzamento { $id } è usato due volte
job-no-such-setup = nessun piazzamento { $id } in setups
job-back-of-itself = un piazzamento non può essere il retro di sé stesso
job-back-of-a-back = il piazzamento { $id } è già un retro: un retro non si capovolge di nuovo
job-two-backs = il piazzamento { $id } ha due retri: una tavola ha un solo retro
job-dowels-no-back = i fori per spina si fanno con il fronte di una tavola che ha un retro, e il piazzamento { $id } non ne ha
job-pieces-spacing = gli incastri devono distare almeno due misure: almeno il doppio di { $size }
job-pieces-shifts = { $count } spostamenti di giunta, ma la griglia ha { $seams } giunte in quel senso
job-pieces-two-sided = un piazzamento a tasselli non può ancora essere a due facce
job-pieces-copies = un piazzamento a tasselli non può ancora avere istanze, e «{ $part }» ne ha
job-pieces-placed = un piazzamento a tasselli non può ancora avere un pezzo collocato altrove rispetto al disegno, e «{ $part }» lo è
job-dowels-not-through = i fori per spina attraversano la tavola fino al piano di sacrificio: imposta «Sotto il grezzo» alla profondità delle spine
job-dowel-not-circle = la forma { $shape } non è un cerchio disegnato: un foro per spina lo è
job-dowel-off-axis = il foro per spina { $shape } è a { $off } dalla linea attorno a cui si capovolge la tavola: sulla tavola capovolta mancherebbe la sua spina
job-part-twice = il pezzo { $id } è elencato due volte
job-part-name-taken = un altro pezzo si chiama "{ $name }"
# "parts" is a place in the project file.
job-no-part = nessun pezzo { $id } in parts
job-part-order = tutte le lavorazioni del pezzo { $part } devono venire prima di quelle del pezzo { $before }

## Placement and depths

job-scale-range = deve essere da { $low } a { $high }, trovato { $got }
# end_depth is a field of the project file.
job-start-below-end = deve essere minore di end_depth ({ $end }), trovato { $got }
job-on-line-clearance = una contornatura sulla linea non ha un lato su cui tagliare di più; deve essere 0, trovato { $got }

## Surfacing

# Fractions of the tool diameter.
job-surface-stepover = deve essere da { $low } a { $high } del diametro dell'utensile, trovato { $got }
job-surface-too-deep = una spianatura non può scendere sotto il fondo del grezzo (spessore { $thickness }), trovato { $got }

## Which shapes an operation cuts

job-selector-empty = il selettore richiede un DXF, un'immagine, un testo, un layer o delle forme
job-exclude-no-source = si possono escludere forme solo da un intero DXF, immagine o testo
# $source is "dxf", "image" or "text"; $id its number.
job-exclude-missing = la forma { $shape } non è più { $source ->
    [dxf] nel DXF
    [image] nell'immagine
    [group] gruppo
   *[text] nel testo
} { $id }: scegli di nuovo le forme da escludere
job-selector-one-source = un selettore indica un solo DXF, immagine o testo, non di più
# The part in braces is written in the project file as it is; $text is a number.
job-select-letter = la forma { $shape } è una lettera di un testo e cambia ogni volta che il testo viene rigenerato: seleziona invece il testo ({"{"}"text": { $text }{"}"})
job-select-traced = la forma { $shape } è vettorizzata da un'immagine e cambia ogni volta che l'immagine viene vettorizzata di nuovo: seleziona invece l'immagine ({"{"}"image": { $image }{"}"})
job-select-centre-lines = l'immagine { $image } è vettorizzata come linee mediane aperte: tagliale con un segui percorso, o vettorizza l'immagine come contorni

## Operations

job-on-line-corners = una contornatura sulla linea non ha angoli interni da liberare
job-tbone-wall = un T-bone ha bisogno della parete lungo cui va: la più lunga o la più corta
job-wall-only-tbone = solo un T-bone ha una parete lungo cui andare
job-corner-chosen-twice = due scelte per l'angolo in { $at }
job-starts-not-finite = ogni punto di partenza richiede x e y finiti
job-stepover-at-most-1 = deve essere al massimo 1 (una frazione del diametro dell'utensile), trovato { $got }
job-on-line-finish = una contornatura sulla linea non ha una parete da rifinire; usa interno o esterno
# Lengths without their unit.
job-skin-above-step-down = deve essere al massimo la profondità di passata ({ $step_down }), trovato { $got }
job-skin-above-cut = deve essere minore del taglio ({ $cut }, profondità finale meno profondità iniziale), trovato { $got }
job-skin-above-tabs = deve essere minore dell'altezza dei ponticelli ({ $height }), trovato { $got }
job-pocket-finish-negative = deve essere 0 o più, trovato { $got }
job-pocket-finish-zero = non lascia nulla da rifinire: dai un sovrametallo alle pareti o al fondo
job-pocket-finish-through = una tasca passante non ha fondo da rifinire: imposta il sovrametallo del fondo a 0
job-pocket-finish-rest = una tasca di ripresa è già una ripassata leggera e non prende una passata di finitura

## Lists

# Messages joined: "a; b; c" and "a, b, c".
job-semicolons = { $list }; { $last }
job-commas = { $list }, { $last }

## Project files that can't be read

# $found is the schema_version in the file, as written there ("missing" when there is none).
job-error-version = La schema_version { $found } del progetto non è supportata: questa versione di Chipload legge dalla { $oldest } alla { $current }. Aggiorna Chipload o controlla il file.
job-error-too-old = La schema_version { $found } del progetto è di prima dei progetti e non viene più letta. Aprilo con Chipload 0.3.0 e salvalo, oppure importa di nuovo il suo DXF.
# $reason is why the old file can't be carried forward, in English: it names the file's fields.
job-error-cannot-migrate = Questo progetto (schema_version { $from }) non si può aprire: { $reason }
# $reason is the operating system's or JSON reader's own words, or one of the job-error texts below.
job-error-unreadable = Impossibile leggere il file di progetto { $path }: { $reason }
# $reason is the JSON reader's own words, or the project's problems joined by semicolons.
job-error-invalid = File di progetto non valido { $path }: { $reason }
job-error-not-object = deve contenere un oggetto JSON
# $error is the operating system's words.
job-error-cannot-write = impossibile scrivere: { $error }
job-error-no-backup = impossibile conservare la versione precedente come .bak: { $error }
# On the command line, after `set`: $paths are the values set, as paths in the project file.
job-set-would-not-load = il progetto non si caricherebbe dopo aver impostato { $paths }: { $reason }
job-set-back-follows-front = { $path } non si può impostare: { $back } è { $front } capovolto e ne condivide il grezzo e lo zero pezzo. Imposta invece { $instead }.
job-path-moved = { $path } non esiste più in un progetto: dallo schema 41 i posizionamenti di un pezzo sono nei suoi piazzamenti. Usa { $instead }.

## The tool library and machine profiles

# $path is the library, settings or recovery file; $found its schema_version as written there.
job-library-error-version = { $path }: la schema_version { $found } non è supportata: questa versione di Chipload legge la { $current }. Aggiorna Chipload o controlla il file.
# $reason is the operating system's or JSON reader's own words, or a job- text.
job-library-error-unreadable = Impossibile leggere { $path }: { $reason }
# $reason is the JSON reader's own words, or the file's rule violations (in English).
job-library-error-invalid = { $path } non valido: { $reason }
job-library-error-unwritable = Impossibile scrivere { $path }: { $reason }
# A change the library refuses: $reason is one of the texts below, or the app's own words.
job-library-error-refused = { $reason }
job-library-no-tool = nessun utensile di nome "{ $name }"
job-library-no-machine = nessuna macchina di nome "{ $name }"
job-library-no-material = nessun materiale di nome "{ $name }"
job-library-material-exists = esiste già un materiale di nome "{ $name }"
# $entry is "tool" or "machine".
job-library-no-entry = { $entry ->
    [machine] nessuna macchina
   *[tool] nessun utensile
} di nome "{ $name }"
# A file to import that holds the other library: $path is the file, $hint one of the two texts after it.
job-library-other-file = { $path }: { $hint }
job-library-holds-machines = questo file contiene profili macchina, non utensili: importalo come macchine
job-library-holds-tools = questo file contiene utensili, non profili macchina: importalo come utensili
# A value that differs between a project and the library, or a library and a file:
# "diameter 6 mm -> 8 mm". $what is job-library-field; $from and $to its values. Values
# that are words of the project file (endmill, vbit, cw, ccw, files, program, mm, inch,
# bottom-left, …) and names are written as they are.
job-library-change = { $what } { $from } -> { $to }
job-library-field = { $field ->
    [type] tipo
    [diameter] diametro
    [flutes] taglienti
    [centre-cutting] taglio al centro
    [rpm] velocità mandrino
    [angle] angolo
    [tip] punta
    [corner-radius] raggio di spigolo
    [id] id
    [cutting-values] valori di taglio
    [post] post
    [G-code-units] unità G-code
    [tool-changes] cambi utensile
    [safe-Z] Z sicura
    [spindle] mandrino
    [max-feed] avanzamento max
    [path-blend] raccordo del percorso
    [travel] corse
    [work-zero] zero pezzo
    [max-overcut] prof. max sotto grezzo
    [tool-values] valori di un utensile
    [style-tool] utensile
    [style-settings] lavorazione
   *[other] { $field }
}
# An angle in degrees, $degrees without its unit.
job-library-degrees = { $degrees }°
# No value.
job-library-none = nessuno
job-library-yes-no = { $value ->
    [yes] sì
    [no] no
   *[unknown] sconosciuto
}
# The travel of a machine: $x and $y without their unit, $z with it.
job-library-travel = X{ $x } Y{ $y } Z{ $z }
job-library-work-zero-origin = origine del disegno
# $corner is a word of the project file: bottom-left, top-right, …
job-library-work-zero-stock = grezzo { $corner }
# $x and $y are lengths without their unit.
job-library-work-zero-point = punto X{ $x } Y{ $y }
# A tool's cutting values: feeds and the step down with their units, the stepover a fraction.
job-library-cutting = cava { $slot_feed } / { $slot_step_down }, svuotamento { $feed } / { $step_down } × { $stepover }, affondamento { $plunge }
job-library-values-moved = { $material }: i valori di { $tool } sono ora i suoi dati di taglio per { $material }
job-library-values-dropped = { $material }: i valori di un utensile non presente nella libreria (uid { $uid }) sono stati scartati
job-library-other-values = altri valori
job-shapes-no-entry = questa voce non esiste nella libreria di forme
job-shapes-bad-name = «{ $name }» non può essere un nome: da 1 a { $most } caratteri, nessuno di / \ : * ? " < > |, senza punto o spazio all'inizio
# A library tool put into a project: $id is its number there.
job-library-tool-there = utensile { $id } (già nel progetto)
job-library-tool-added = utensile { $id } (aggiunto)
# $taken is the number the tool has in the library, taken in the project by another tool.
job-library-tool-added-as = utensile { $id } (aggiunto come { $id }; l'utensile { $taken } era già usato)
# How a project's tool or machine stands to the library entry it was copied from. $entry
# is "tool" (a library tool) or "profile" (a machine profile); $name the entry's name.
job-link-none = non dalla tua libreria
job-link-missing-named = { $entry ->
    [profile] il profilo
   *[tool] l'utensile di libreria
} "{ $name }" non è nella tua libreria
job-link-missing = { $entry ->
    [profile] il suo profilo
   *[tool] il suo utensile di libreria
} non è nella tua libreria
job-link-same = { $entry ->
    [profile] dal profilo
   *[tool] dall'utensile di libreria
} "{ $name }"
# $changes lists what updating would change (job-library-change texts).
job-link-differs = differisce { $entry ->
    [profile] dal profilo
   *[tool] dall'utensile di libreria
} "{ $name }": { $changes }

## Importing a library file

# $list is "tools" or "machines", the list in the file.
job-import-empty = Il file non contiene { $list ->
    [machines] macchine
   *[tools] utensili
}.
# $names are the entries' names, separated by commas.
job-import-added = Aggiunti: { $names }
job-import-new = Nuovi: { $names }
job-import-same = Già nella libreria: { $names }
# $differences are job-library-change texts joined by semicolons.
job-import-replaced = Sostituito: { $name } (file: { $differences })
job-import-kept = Tenuto il tuo: { $name } (file: { $differences })
job-import-differs = Diverso dal tuo: { $name } (file: { $differences })
job-import-default = Predefinito: { $name }
job-import-becomes-default = Diventa il predefinito: { $name }
job-polygon-sides = un poligono ha da { $least } a { $most } lati, ricevuto { $got }
job-star-inner = il raggio interno di una stella è maggiore di 0 e minore del suo raggio ({ $most }), ricevuto { $got }
job-ellipse-axis = un asse dell'ellisse deve superare { $least }, ricevuto { $got }

# Styles: operations saved by name (docs/specs/styles.md). $reason is in English.
job-style-unreadable = lo stile «{ $name }» non può essere letto: { $reason }
job-style-exists = esiste già uno stile chiamato «{ $name }» (sostituiscilo o scegli un altro nome)
job-style-none = nessuno stile chiamato «{ $name }»
job-style-no-operation = il progetto non ha la lavorazione { $number }
job-style-tool-not-in-library = l'utensile { $tool } non è nella tua libreria: salvalo prima nella libreria
# What differs between two styles of the same name: theirs and the other one's.
job-style-these-settings = queste impostazioni
job-style-other-settings = altre impostazioni
job-instance-twice = due istanze hanno il numero { $id }
job-spline-points = { $closed ->
    [closed] una spline chiusa
   *[open] una spline aperta
} richiede almeno { $least } punti, ne ha { $got }
job-spline-closed-direction = una spline chiusa non ha estremi a cui dare una direzione
job-spline-direction-range = deve essere maggiore di -π e al massimo π radianti (da -180° a 180°), ricevuto { $got }
job-radii-count = un raggio per punto: { $wanted }, ricevuti { $got }
job-radius-at-end = l'estremità di una polilinea aperta non ha un angolo da arrotondare
job-radius-not-a-corner = i suoi lati si raccordano senza spigolo, o proseguono dritti o tornano indietro: nessun angolo da arrotondare
job-radius-too-large = è troppo grande per i lati accanto: al massimo { $most }
job-cove-beside-arc = un guscio richiede due lati dritti: un lato di questo angolo è un arco (un raggio positivo lo arrotonda)
job-cove-too-large = è un guscio troppo grande per i lati accanto: al massimo { $most } di profondità
job-radii-and-corner-radius = indica un raggio per tutti gli angoli oppure un raggio per angolo (allora il raggio d'angolo è 0)
