# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = Lingua
menu-language-system = Sistema
menu-language-review = { $language } (revisione cercata)
# File menu.
menu-new-project = Nuovo…
menu-open = Apri…
menu-open-recent = Apri recenti
# Empties the list of recent projects.
menu-clear-list = Svuota elenco
menu-import-dxf = Importa DXF, SVG o STL…
menu-import-image = Importa immagine…
menu-import-image-hover = Vettorizza un'immagine in forme, per l'incisione a V
menu-open-path = Apri percorso…
menu-import-image-path = Importa immagine da percorso…
menu-several-dxfs = Più file di disegno: aggiornane uno dal Browser (clic destro su di esso)
menu-add-dxf = Aggiungi DXF o SVG al progetto…
menu-add-dxf-hover = Un DXF o SVG in questo progetto, accanto a ciò che c'è: posizionato e aggiornato per conto suo
menu-add-dxf-path = Aggiungi DXF o SVG da percorso…
menu-save = Salva
menu-save-as = Salva come…
menu-save-path = Salva in percorso…
menu-export = Esporta G-code
menu-export-as = Esporta G-code come…
menu-export-all = Esporta tutti i piazzamenti…
menu-export-all-hover = Il G-code e la scheda di attrezzaggio di ogni piazzamento in una volta, chiamati -S1, -S2 …; non si scrive nulla se un piazzamento non si calcola
menu-export-path = Esporta G-code in percorso…
menu-export-dxf = Esporta disegno come DXF…
menu-export-dxf-hover = Le forme mostrate nell'area di disegno, sui loro layer, per un laser, un programma CAD o un preventivo
menu-construction = Costruzione
menu-construction-hover = Geometria di costruzione: mostrata a puntini e agganciabile, ma mai lavorata. Per linee e cerchi guida
menu-toggle-construction = Geometria di costruzione sì o no
menu-quit = Esci

# Edit: undo, and the selected drawn shapes.
menu-undo = Annulla
menu-redo = Ripeti
menu-only-drawn = Solo forme disegnate; quelle importate cambiano solo con il loro file
menu-copy = Copia
menu-paste = Incolla
menu-mirror-left-right = Specchia sinistra–destra
menu-mirror-up-down = Specchia alto–basso
menu-mirror-hover = Ribalta le forme disegnate selezionate attorno al centro del loro riquadro
menu-delete-shapes = Elimina
menu-delete-shapes-hover = Elimina la selezione: forme disegnate, oppure un testo, un'immagine o un DXF interi; una singola forma di un disegno importato cambia solo con il suo file
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = Copia come selettore

# Job menu.
menu-cancel-generation = Annulla calcolo
menu-generate = Calcola

# View menu.
menu-fit-view = Adatta vista
menu-top-view = Vista dall'alto
menu-measure = Misura
menu-measure-hover = Due clic danno distanza, ΔX, ΔY e angolo
menu-3d-view = Vista 3D
menu-z-scale = Scala Z in 3D
menu-reverse-orbit = Inverti la rotazione sinistra-destra in 3D
menu-reverse-orbit-hover = Un trascinamento a sinistra o a destra muove la vista intorno al modello, come faceva Chipload prima, invece di ruotare il modello con il mouse
menu-sim-detail = Dettaglio della simulazione
menu-sim-detail-normal = Normale
menu-sim-detail-fine = Fine
menu-sim-detail-hover = Fine: celle più piccole, fino a 16 milioni, quindi la simulazione richiede fino a dieci volte più tempo. In 3D, ingrandisci per vedere il dettaglio.
menu-show-grid = Mostra griglia
menu-snap = Aggancia a griglia e forme
menu-show-grid-hover = Linee sulla griglia di aggancio, una più marcata ogni dieci
menu-show-rulers = Mostra righelli
menu-show-rulers-hover = Righelli sui bordi superiore e sinistro dell'area di disegno in vista dall'alto: coordinate del disegno, il cursore segnato
menu-show-turn-axis = Mostra asse di capovolgimento
menu-show-turn-axis-hover = La linea attorno a cui si capovolge una tavola a due facce, tratteggiata sulla tavola
menu-show-legend = Mostra legenda
menu-fold-panels = Nascondi i pannelli
menu-open-panels = Mostra i pannelli
menu-panels-hover = L'area di disegno più grande: tutti i pannelli nascosti, e di nuovo come prima
menu-panels = Pannelli
menu-reset-layout = Ripristina la disposizione
menu-reset-layout-hover = I pannelli al loro posto iniziale: il Browser a sinistra, Proprietà e Forme a destra, il Rapporto in basso
menu-auto-update = Aggiorna percorso utensile automaticamente
menu-auto-update-hover = Calcola da solo mezzo secondo dopo ogni modifica
menu-show-toolpath = Mostra percorso utensile
menu-show-toolpath-hover = Nascondi il percorso utensile per vedere il disegno o il grezzo simulato
menu-show-drawing = Mostra disegno
menu-show-drawing-hover = Nascondi il disegno per vedere solo il grezzo o il percorso utensile
menu-show-images = Mostra immagini
menu-show-images-hover = Le immagini vettorizzate in forme, tenui sopra il grezzo
# The stock: the material being cut, as the simulation shows it.
menu-simulate = Simula
menu-simulation-hint = Mostra il grezzo come lo lascia il programma: ogni movimento tagliato con la forma dell'utensile (più scuro è più profondo; rosso è sotto il grezzo). Solo visualizzazione.
# The unit's name, as a choice next to "mm".
menu-units-inch = pollici
# Draw menu.
menu-draw-circle = Cerchio
menu-draw-rectangle = Rettangolo
menu-draw-ellipse = Ellisse
menu-draw-polyline = Polilinea
menu-draw-text = Testo
menu-draw-text-hover = Scrivi un testo, poi fai clic dove inizia
menu-draw-frame = Cornice…
menu-draw-frame-hover = Una cornice per un'insegna: attorno alla selezione o di una misura, con bordi
menu-frame-selection = Cornice intorno alla selezione…
menu-frame-selection-hover = Una cornice intorno alle forme selezionate, solo disegnata: nessuna operazione. PROCEDURE GUIDATE > Insegna crea un'insegna completa
menu-wizard-sign = Nuova insegna…
menu-wizard-sign-hover = Un'insegna intera in un passo: le parole, una cornice che le segue e ogni operazione che la taglia
menu-wizard-two-sided = Due facce…
menu-wizard-two-sided-hover = Un retro per la tavola con le sue spine in un passo, o il retro che c'è modificato
menu-wizard-relief = Rilievo…

# Help menu.
menu-user-guide = Guida utente
menu-shortcuts = Scorciatoie da tastiera
menu-about = Informazioni e licenze

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = pezzo { $part } di { $count }
menu-status-all-parts = tutti i pezzi
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = ciclo { $time }
menu-status-time-hover = Tempo ciclo stimato (il report ha i dettagli)
menu-status-active-part = pezzo attivo: { $name }
menu-status-active-part-hover = Le nuove lavorazioni vanno nel pezzo attivo (Browser, clic destro su un pezzo)
menu-status-units-hover = Le lunghezze sono mostrate in queste unità (Vista > Unità)
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = griglia { $step }
menu-status-grid-hover = Il passo della griglia: i clic durante il disegno vi si agganciano (G la nasconde)
menu-status-post-hover = Il post-processore (Macchina)
# Pieces in all, from every part that is cut.
menu-status-pieces = { $count ->
    [one] { $count } pezzo
   *[other] { $count } pezzi
}
menu-status-copies = { $count ->
    [one] tagliato una volta
   *[other] tagliato { $count } volte
}
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = (pezzo X { $x }  Y { $y })
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — agganciato a { $target }
menu-generating = Calcolo…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = Trascinamento a ({ $x }, { $y }){ $snapped } (Alt: niente aggancio; Shift: passi di 15°; su un segmento Ctrl inserisce un punto, Shift lo curva)
menu-dragging-instance = Spostamento dell'istanza (Shift: passi di 15°; Esc la rimette a posto)
menu-status-hint = [Spazio+trascina] sposta la vista · un [clic] seleziona un disegno, immagine, testo o gruppo intero · [doppio clic] un contorno · [Ctrl+clic] aggiunge o lascia fuori · [Esc] annulla la selezione
menu-status-simulate-hint = Simula: [trascina] per spostare (3D: ruotare) · clic sul numero di un'operazione la apre · [F6] torna a Modifica
menu-join-ends = Unisci estremi…
menu-join-ends-hover = Unisci in una sola le polilinee disegnate aperte i cui estremi quasi si toccano: quelle selezionate, o tutte se nessuna è selezionata
menu-join-ends-disabled-hover = Non ci sono forme disegnate. Le forme di un DXF si possono unire dopo averlo esploso (clic destro su di esso nel Browser).
menu-draw-arc = Arco
menu-draw-slot = Asola
menu-draw-polygon = Poligono
menu-polygon-sides = Lati
menu-polygon-star = Stella
menu-polygon-star-hover = Disegna una stella: un angolo interno tra ogni due punte; Lati diventa il numero di punte
menu-polygon-inner = Interno
menu-polygon-inner-hover = La distanza degli angoli interni dal centro, come parte del raggio: 0,382 la classica stella a cinque punte, 0,5 una grassa, 0,2 una sottile
menu-modify-offset = Offset
menu-modify-fillet = Raccordo
menu-modify-chamfer = Smusso
menu-modify-trim = Taglia
menu-modify-extend = Estendi
menu-modify-break = Spezza
menu-modify-union = Unisci
menu-modify-subtract = Sottrai
menu-modify-intersect = Interseca
menu-modify-array = Serie
menu-modify-polar-array = Serie polare

menu-bar-file = File
menu-bar-edit = Modifica
menu-bar-view = Vista
menu-bar-draw = Disegna
menu-bar-modify = Trasforma
menu-bar-operation = Lavorazione
menu-bar-wizards = Procedure guidate
menu-bar-library = Libreria
menu-bar-help = Aiuto
menu-preferences = Preferenze…
menu-preferences-hover = Preferenze nel Browser, sotto la Libreria: unità, lingua, tema colori, scheda di preparazione, aggiornamento automatico
menu-draw-spline = Spline
menu-modify-mirror = Specchia rispetto a un asse
menu-modify-scale = Scala in base a una lunghezza
menu-polyline-radius = Raggio
menu-polyline-radius-hover = Ogni angolo della polilinea disegnata è arrotondato con questo raggio (0: vivo); un angolo con lati troppo corti riceve il massimo che ci sta
menu-polyline-line = Linea
menu-polyline-line-hover = I lati successivi sono linee dritte
menu-polyline-arc = Arco
menu-polyline-arc-hover = I lati successivi sono archi, ognuno prosegue senza spigolo dal lato prima; il clic fissa dove finisce

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = Taglia
edit-menu-paste-here-hover = Incolla qui le forme copiate, centrate
edit-menu-layer = Layer
edit-menu-new-layer = Nuovo layer…
edit-menu-new-layer-hover = Scrivi un nome e premi Invio: le forme disegnate selezionate vanno su quel layer
edit-menu-layer-moved = { $count ->
    [one] La forma ora è sul layer «{ $layer }».
   *[other] { $count } forme ora sono sul layer «{ $layer }».
}
edit-menu-layer-refused = Impossibile cambiare il layer
edit-menu-properties = Proprietà
edit-menu-properties-hover = Mostra la selezione nel pannello Proprietà
edit-menu-delete-points = { $count ->
    [one] Elimina punto
   *[other] Elimina { $count } punti
}
edit-menu-start-here = Inizia il taglio qui
edit-menu-start-here-hover = Ogni operazione che lavora questo contorno inizia in questo punto
edit-menu-start-here-disabled-hover = Nessuna operazione con punto di inizio lavora questo contorno
edit-menu-delete-segment = Elimina segmento
edit-menu-delete-segment-hover = Toglie questo segmento: a un'estremità la polilinea si accorcia, nel mezzo diventa due, una chiusa si apre qui
edit-menu-delete-segment-disabled-hover = Clic destro su un segmento di una polilinea. Un rettangolo, poligono, cerchio o ellisse richiede prima Crea punti modificabili
edit-menu-segment-deleted = Segmento di S{ $id } eliminato
edit-menu-segment-split = S{ $id } ora è in due: S{ $new } è il pezzo nuovo
edit-menu-points-least = La forma ha bisogno di almeno { $least } punti: eliminarli ne lascerebbe meno
edit-menu-points-deleted = { $count ->
    [one] Punto eliminato.
   *[other] { $count } punti eliminati.
}
edit-menu-points-refused = Impossibile eliminare i punti
edit-menu-started-here = Il taglio ora inizia nel punto.
edit-menu-make-points = Crea punti modificabili
edit-menu-make-points-hover = Trasforma la forma in una polilinea di cui puoi trascinare, aggiungere ed eliminare i punti; mantiene il suo numero, quindi le sue lavorazioni la tagliano ancora
edit-menu-points-made = S{ $id } ora è una polilinea: trascina i suoi punti o modificali nel suo modulo
edit-menu-points-not-made = Impossibile creare punti modificabili
