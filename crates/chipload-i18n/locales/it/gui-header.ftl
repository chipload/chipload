# The header: the top bar and the ribbon of grouped buttons (crates/chipload-gui/src/app/header.rs).

# Export's hover text. $count is the number of parts that are cut (always more than one),
# $part the name of the part the preview shows.
header-export-hover = Salva il G-code verificato
header-export-hover-parts = Salva il G-code verificato di ogni pezzo lavorato ({ $count } pezzi)
header-export-hover-parts-shown = Salva il G-code verificato di ogni pezzo lavorato ({ $count } pezzi); l'anteprima mostra solo "{ $part }"
header-export-generating-hover = Salva il G-code appena è calcolato
header-export-first-hover = Calcola prima

# The top bar's icon buttons.
header-open-hover = Apri un progetto
header-save-hover = Salva il progetto
header-undo = Annulla
header-redo = Ripeti
# The colour theme button: what is set now, a click goes on to the next.
header-theme-system-hover = Tema colori: come il sistema. Clic per il successivo.
header-theme-light-hover = Tema colori: chiaro. Clic per il successivo.
header-theme-dark-hover = Tema colori: scuro. Clic per il successivo.

# The tab with the open project's file name.
header-new-project = Nuovo progetto
header-tab-unsaved-hover =
    { $path }
    Modifiche non salvate
header-tab-not-saved-hover = Non ancora salvato

# The ribbon's groups: their captions (shown in capitals) open the menu of the same name.
header-group-file = File
header-group-draw = Disegna
header-group-operation = Lavorazione
# FILE: short words under icons.
header-new = Nuovo
header-new-hover = Un nuovo progetto o un'insegna, un disegno importato o un progetto aperto: le scelte della schermata iniziale
header-open = Apri
header-import = Importa
header-import-hover = Nuovo progetto da un DXF o SVG
header-save = Salva

# DRAW: short words under icons, and what each does.
header-circle = Cerchio
header-circle-hover = Disegna un cerchio: centro, poi un punto sul cerchio
header-rectangle = Rettangolo
header-rectangle-hover = Disegna un rettangolo: due angoli opposti
header-polyline = Polilinea
header-polyline-hover = Disegna una polilinea: fai clic sui punti
header-text = Testo
header-text-hover = Scrivi un testo: fai clic dove inizia, poi digitalo in Proprietà
header-sign = Insegna
header-sign-hover = Nuova insegna…: parole, una cornice, lo stile e gli utensili in un dialogo; l'insegna viene disegnata e ogni operazione che la taglia aggiunta
header-two-sided = Due facce
header-two-sided-hover = Due facce…: un retro per la tavola, capovolta, con spine per rimetterla esattamente a posto, in un dialogo
header-image = Immagine
header-image-hover = Vettorizza un'immagine in forme, per un'incisione a V o un segui percorso
header-add-dxf = DXF/SVG
header-add-dxf-hover = Un DXF o SVG in questo progetto, accanto a ciò che c'è: posizionato e aggiornato per conto suo
# "FILE > Import": the ribbon group FILE and its Import button.
header-add-dxf-first-hover = Importa prima un DXF o SVG (FILE > Importa)
header-model = Modello 3D
header-model-hover = Un modello STL per un rilievo, in questo progetto (o in uno nuovo)
# OPERATION: "Follow" is the short word under the icon for a Follow path operation.
header-follow = Segui
# $operation is what the operation does (a hover text of its own).
header-needs-selection-hover = { $operation }. Seleziona prima le forme.
header-select-shapes-first = Seleziona prima le forme
header-new-profile = Nuova contornatura
header-new-pocket = Nuova tasca
header-new-vcarve = Nuova incisione a V
header-new-follow-path = Nuovo segui percorso
header-new-chamfer = Nuovo smusso
header-new-holes = Nuovi fori
header-new-surface = Nuova spianatura
header-new-relief = Nuovo rilievo

# LIBRARY
header-machines = Macchine
header-relief = Rilievo
header-relief-hover = Un rilievo da un modello 3D in un passo: ruotato, tagliato, dimensionato, sgrossato, con sfondo o ritaglio
header-tool-library = Libreria utensili

# VIEW
header-measure = Misura
header-measure-hover = Due clic danno distanza, ΔX, ΔY e angolo. Ciò che viene mostrato è sulla barra dell'area di disegno.

# Generate and Export at the ribbon's right end.
header-export = Esporta
header-cancel = Annulla
header-cancel-hover = Interrompi il calcolo
header-generate = Calcola
header-generate-hover = Pianifica i percorsi utensile, scrivi e verifica il G-code
# Generate is greyed out: the project has no operations yet.
header-generate-no-operations = Ancora niente da calcolare: seleziona delle forme, poi aggiungi una lavorazione (Contornatura, Tasca, …)
header-arc = Arco
header-arc-hover = Disegna un arco: inizio, fine, poi un punto per cui passa
header-slot = Asola
header-slot-hover = Disegna un'asola: i centri delle estremità, poi la larghezza
header-polygon = Poligono
header-polygon-hover = Disegna un poligono regolare: il centro, poi un vertice (il numero di lati nella barra di stato)
header-group-modify = Trasforma
header-group-wizards = Procedure guidate
header-offset = Offset
header-offset-hover = Una forma a distanza da quelle selezionate: spostati dal lato voluto, clicca o digita la distanza
header-fillet = Raccordo
header-fillet-hover = Arrotonda un angolo di qualsiasi forma disegnata con un arco: fai clic sull'angolo, senza selezionare prima la forma (è evidenziato quando il cursore è vicino); Maiusc+clic arrotonda ogni angolo. Un raggio negativo lo taglia verso l'interno attorno all'angolo: un guscio
header-chamfer = Smusso
header-chamfer-hover = Taglia dritto un angolo di qualsiasi forma disegnata: fai clic sull'angolo, senza selezionare prima la forma (è evidenziato quando il cursore è vicino); Maiusc+clic taglia ogni angolo. Per un arco verso l'interno attorno all'angolo, usa Raccordo con un raggio negativo (un guscio)
header-trim = Taglia
header-trim-hover = Togli il pezzo di una forma disegnata sotto il cursore, fin dove altre forme la incrociano: clicca il pezzo
header-extend = Estendi
header-extend-hover = Allunga l'estremità diritta di una forma aperta fino alla forma successiva: clicca vicino all'estremità
header-break = Spezza
header-break-hover = Spezza una forma disegnata nel punto cliccato: una aperta in due, una chiusa si apre lì
header-union = Unisci
header-union-hover = Unisci le forme chiuse selezionate in una: tutto ciò che una di esse copre
header-subtract = Sottrai
header-subtract-hover = Ritaglia le forme chiuse selezionate dalla forma che clicchi dopo
header-intersect = Interseca
header-intersect-hover = Tieni ciò che tutte le forme chiuse selezionate coprono
header-array = Serie
header-array-hover = Copie delle forme disegnate selezionate in una griglia: colonne, righe e spaziatura sotto Selezione
header-polar-array = Serie polare
header-polar-array-hover = Copie delle forme disegnate selezionate attorno a un centro che clicchi: numero e angolo sotto Selezione
header-new-flute = Nuova scanalatura
header-new-pattern = Nuovo motivo
header-new-prism = Nuovo prisma
header-new-moulding = Nuova modanatura
header-rectangle-centre-hover = Disegna un rettangolo: il centro, poi un angolo
header-ellipse = Ellisse
header-ellipse-hover = Disegna un'ellisse: due angoli del riquadro che la contiene
header-ellipse-centre-hover = Disegna un'ellisse: il centro, poi un angolo del suo riquadro
header-rectangle-aligned-hover = Disegna un rettangolo: i due estremi di un lato, poi la larghezza
header-variants-hint = La freccia, o un clic destro: altri modi di disegnarlo
header-circle-two-hover = Disegna un cerchio: i due estremi di un diametro
header-circle-three-hover = Disegna un cerchio: tre punti sul cerchio
header-arc-centre-hover = Disegna un arco: il centro, l'inizio, poi la fine
header-polygon-side-hover = Disegna un poligono regolare: il centro, poi il punto medio di un lato (in chiave)
header-polygon-edge-hover = Disegna un poligono regolare: i due estremi di un lato; sta alla sua sinistra
header-spline = Spline
header-spline-hover = Disegna una spline: fai clic sui punti per cui passa una curva liscia
header-mirror = Specchia
header-mirror-hover = Specchia le forme disegnate selezionate rispetto a un asse: clicca i suoi due punti, o una linea retta come un asse centrale
header-scale = Scala
header-scale-hover = Scala la selezione in base a una lunghezza: clicca due punti, poi scrivi la lunghezza che deve avere la loro distanza, o clicca un terzo punto a quella distanza. Il primo punto resta
header-slot-arc-hover = Disegna un'asola ad arco: il centro del suo arco, inizio e fine della sua linea mediana, poi la larghezza
