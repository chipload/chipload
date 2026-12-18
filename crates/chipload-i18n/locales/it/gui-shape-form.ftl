# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = percorso S{ $id }
shape-form-title-circle = Cerchio S{ $id }
shape-form-title-rectangle = Rettangolo S{ $id }
shape-form-title-polyline = Polilinea S{ $id }

# The drawing layer the shape is on.
shape-form-layer = Layer
shape-form-radius = Raggio
shape-form-length = Lunghezza (X)
shape-form-width = Larghezza (Y)
shape-form-angle = Angolo
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = Chiusa
shape-form-closed-checkbox = torna al primo punto
shape-form-start-direction = Direzione iniziale
shape-form-end-direction = Direzione finale
shape-form-direction-automatic = automatica
shape-form-direction-set = Imposta
shape-form-direction-set-hover = Dai a questo estremo una direzione propria, partendo da quella che ha ora (gradi, 0 = +X, antiorario)
shape-form-direction-auto = Auto
shape-form-direction-auto-hover = Torna alla direzione data dal suo tratto finale
shape-form-direction-along = Lungo ciò che tocca
shape-form-direction-along-hover = Prosegui senza spigolo la linea, l'arco, la polilinea o la spline che finisce in questo punto
shape-form-directions-dropped = Chiusa, la spline non ha estremi: le sue direzioni sono state tolte
# Del is the keyboard key.
shape-form-delete = Elimina forma  (Del)
shape-form-delete-hover = Le lavorazioni che la usano vengono segnalate finché la loro geometria non viene scelta di nuovo

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = Nell'area di disegno: trascina un quadrato per spostare un punto (Shift: passi di 15°) · Ctrl+clic sui quadrati ne sceglie diversi, trascinane uno per spostarli insieme · trascina una linea (o la sua maniglia tonda centrale) per spostare quel segmento · Ctrl+trascina per inserirvi un nuovo punto · Shift+trascina per curvare il segmento in un arco (bulge) · il riquadro tratteggiato la sposta, la ruota e la scala · Alt: niente aggancio

shape-form-corner-radius = Raggio angoli
shape-form-corner-radius-hover = Arrotonda tutti e quattro gli angoli; al massimo metà del lato più corto. Negativo: gusci, ogni angolo tolto da un arco centrato su di esso
# A button that sets the corner radius back to 0.
shape-form-reset = Ripristina
shape-form-sharp-corners = Angoli vivi
# The centre point of a circle or rectangle.
shape-form-centre = Centro

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = Bulge
shape-form-bulge-hover = Curvatura del segmento verso il punto successivo: 0 dritto, 1 mezzo cerchio (antiorario), -1 nell'altro verso
shape-form-insert-point = Inserisci un punto dopo questo
shape-form-delete-point = Elimina questo punto

# An imported shape (from a DXF) can't be edited.
shape-form-imported = Forma S{ $id } (importata, sola lettura)
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = Layer { $layer }, { $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = entità
shape-form-position = Posizione
shape-form-position-hover = Il punto scelto del riquadro che lo circonda (all’inizio l’angolo in basso a sinistra); scrivere un valore lo sposta lì
shape-form-relative = Relativo
shape-form-relative-hover = Spuntato: i numeri scritti spostano la selezione di tanto. Non spuntato: posizionano il punto scelto del suo riquadro
shape-form-anchor-hover = Fai clic su un punto del riquadro della selezione: un angolo, il centro di un lato o il centro. X e Y sono quelli di quel punto
shape-form-size = Dimensione
shape-form-size-hover = Larghezza e altezza del riquadro attorno; un valore scritto scala attorno al centro del riquadro
shape-form-keep-proportions = Mantieni proporzioni
shape-form-keep-proportions-hover = Spuntato: una nuova larghezza o altezza scala in modo uniforme. Non spuntato: stira in un solo verso; i cerchi diventano ellissi, gli archi polilinee che seguono la curva stirata, e i raggi degli angoli restano
shape-form-keep-sides-hover = Spuntato: una nuova lunghezza cambia la larghezza in proporzione, e una nuova larghezza la lunghezza
shape-form-turn = Ruota
shape-form-turn-ccw-hover = Ruota di un quarto in senso antiorario attorno al centro del suo riquadro
shape-form-turn-cw-hover = Ruota di un quarto in senso orario attorno al centro del suo riquadro
shape-form-turn-by = di{" "}
shape-form-turn-by-hover = Digita un angolo e premi Invio per ruotarla di tanto (senso antiorario; negativo: orario)
shape-form-name = Nome
shape-form-name-hover = Il suo nome nel Browser; vuoto: mostrata col suo numero
shape-form-title-slot = Asola S{ $id }
shape-form-title-polygon = Poligono S{ $id }
shape-form-sides = Lati
shape-form-polygon-radius = Raggio
shape-form-polygon-radius-hover = Dal centro a un vertice
shape-form-across-flats = Tra i lati
shape-form-across-flats-hover = Da un lato a quello opposto (due volte la distanza dal centro al punto medio di un lato); cambiarlo cambia il raggio
shape-form-title-star = Stella S{ $id }
shape-form-star = Stella
shape-form-star-checkbox = Angoli interni tra le punte
shape-form-star-hover = Una stella: un angolo interno tra ogni due punte. Deselezionata, un poligono regolare con le stesse punte
shape-form-points = Punte
shape-form-inner = Raggio interno
shape-form-inner-hover = Quanto distano dal centro gli angoli tra le punte; meno del raggio
shape-form-ratio = Rapporto
shape-form-ratio-hover = Il raggio interno come parte del raggio: 0,382 la classica stella a cinque punte. Cambiare il raggio lo mantiene
shape-form-polygon-angle = Angolo
shape-form-polygon-angle-hover = Dove punta il primo vertice, in senso antiorario da +X
shape-form-title-spline = Spline S{ $id }
shape-form-title-ellipse = Ellisse S{ $id }
shape-form-corner-radius-column = Raggio
shape-form-corner-radius-column-hover = Un raggio a un angolo lo arrotonda con un arco tangente a entrambi i lati; il punto resta all'angolo vivo. 0: vivo. Negativo: un guscio, l'angolo tolto da un arco di quella misura centrato su di esso (tra lati dritti)
shape-form-corner-radius-none = Nessun angolo da arrotondare qui: i lati si raccordano senza spigolo, o proseguono dritti o tornano indietro
shape-form-corners = Angoli
shape-form-each-corner = Ogni angolo
shape-form-each-corner-hover = Attivo: un raggio per angolo, numerati in senso antiorario dal primo (in un rettangolo: da quello in basso a sinistra a 0°). Disattivo: un raggio per tutti gli angoli
