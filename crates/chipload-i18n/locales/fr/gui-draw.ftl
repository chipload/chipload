# Drawing shapes with the mouse: the status bar while drawing, and snapping
# (crates/chipload-gui/src/draw.rs). Esc, Enter and Backspace are keyboard keys; the
# grid is the step clicks are rounded to, e.g. "1 mm".

draw-status-circle-start = Cercle : cliquez le centre (grille { $grid }, Esc annule)
draw-status-circle = Cercle de rayon { $radius } : cliquez un point du cercle (grille { $grid }, Esc annule)
draw-status-rectangle-start = Rectangle : cliquez un coin (grille { $grid }, Esc annule)
draw-status-ellipse-start = Ellipse : cliquez un coin de son cadre (grille { $grid }, Esc annule)
# The rectangle's size so far: along X, then along Y.
draw-status-rectangle = Rectangle { $length } x { $width } : cliquez le coin opposé (grille { $grid }, Esc annule)
draw-status-ellipse = Ellipse { $length } x { $width } : cliquez le coin opposé de son cadre (grille { $grid }, Esc annule)
draw-status-polyline-start = Polyligne { $count ->
        [one] { $count } point
       *[other] { $count } points
    } : cliquez le premier point (grille { $grid }, Esc annule)
draw-status-polyline = Polyligne { $count ->
        [one] { $count } point
       *[other] { $count } points
    } : cliquez le point suivant ; Enter ou double-clic la termine ouverte, le premier point la ferme, Backspace retire le dernier point (grille { $grid }, Esc annule)

# Why a click did nothing.
draw-no-size-circle = le cercle n'aurait aucune taille
draw-no-size-rectangle = le rectangle n'aurait aucune taille
draw-no-size-ellipse = l'ellipse n'aurait aucune taille
draw-polyline-too-short = une polyligne demande au moins 2 points
draw-arc-behind = aucun arc tangent n'atteint un point juste derrière : cliquez sur le côté, ou passez aux lignes (L)

# The point the cursor snapped to, on contour #4.
draw-snap-end = extrémité de #{ $contour }
draw-snap-centre = centre de #{ $contour }
draw-snap-middle = milieu de #{ $contour }
draw-snap-intersection = intersection de #{ $contour } et #{ $other }
draw-snap-intersection-self = intersection sur #{ $contour }
draw-snap-quadrant = quadrant de #{ $contour }
draw-snap-perpendicular = perpendiculaire à #{ $contour }
draw-snap-tangent = tangente à #{ $contour }
draw-snap-nearest = sur #{ $contour }

# A value typed while drawing that can't be used.
draw-entry-unreadable = illisible : tapez x,y  @dx,dy  une longueur, ou longueur<angle
draw-entry-needs-point = le premier point : tapez x,y
draw-entry-no-direction = éloignez le curseur du dernier point pour donner la direction
draw-status-arc-start = Dessin d'un arc : cliquez où il commence (grille { $grid }, Échap annule)
draw-status-arc-end = Dessin d'un arc, corde { $length } : cliquez où il finit (grille { $grid }, Échap annule)
draw-status-arc = Dessin d'un arc de rayon { $radius } : cliquez un point par où il passe, ou tapez son rayon (grille { $grid }, Échap annule)
draw-status-slot-start = Dessin d'une rainure : cliquez le centre d'une extrémité (grille { $grid }, Échap annule)
draw-status-slot-end = Dessin d'une rainure, { $length } entre les extrémités : cliquez le centre de l'autre extrémité (grille { $grid }, Échap annule)
draw-status-slot = Dessin d'une rainure de largeur { $width } : cliquez pour donner sa largeur, ou tapez-la (grille { $grid }, Échap annule)
draw-arc-on-a-line = les trois points sont alignés : utilisez l'outil polyligne
draw-no-size-slot = la rainure n'aurait ni longueur ni largeur
draw-entry-radius-too-small = le rayon doit valoir au moins la moitié de la distance entre les extrémités
draw-entry-no-side = placez le curseur du côté où l'arc doit se bomber
draw-status-polygon-start = Dessin d'un polygone : cliquez le centre (grille { $grid }, Échap annule)
draw-status-polygon = Dessin d'un polygone de rayon { $radius } : cliquez un sommet (grille { $grid }, Échap annule)
modify-offset-pick = Décaler : sélectionnez les formes (cliquez-en une ; Ctrl ajoute), Échap termine
modify-offset-status = Décalage { $distance } { $side } : cliquez, ou tapez la distance (Alt : hors grille, Échap termine)
modify-offset-done = { $count ->
    [one] Un décalage ajouté
   *[other] { $count } décalages ajoutés
} à { $distance }.
modify-side-outside = à l'extérieur
modify-side-inside = à l'intérieur
modify-side-left = à gauche
modify-side-right = à droite
modify-corners-round = Coins arrondis
modify-corners-sharp = Coins vifs
modify-corners-hover = Arrondis : le décalage exact, des arcs autour des coins. Vifs : les côtés prolongés jusqu'à se rejoindre, comme un cadre.
modify-offset-count = Nombre
modify-fillet-status = Congé : cliquez un coin (Maj+clic : tous les coins de sa forme), ou cliquez une forme puis une autre pour arrondir entre elles ; un rayon négatif fait des gorges ; Échap termine
modify-chamfer-status = Chanfrein : cliquez un coin (Maj+clic : tous les coins de sa forme), ou cliquez une ligne puis une autre pour couper entre elles ; Échap termine
modify-between-second = Cliquez maintenant la seconde forme, sur la partie à garder ; Échap oublie la première
modify-fillet-radius = Rayon
modify-fillet-radius-hover = 0 rend un coin vif à nouveau. Négatif : une gorge, le coin enlevé par un arc de cette taille centré sur lui (entre côtés droits)
modify-chamfer-distance = Distance
modify-trim-status = Ajuster : cliquez le morceau d'une forme dessinée à enlever ; il s'affiche avant le clic (Échap termine)
modify-extend-status = Prolonger : cliquez près de l'extrémité d'une forme ouverte pour la prolonger jusqu'à la forme suivante (Échap termine)
modify-break-status = Couper : cliquez une forme dessinée là où elle doit être coupée (Échap termine)
modify-extend-closed = une forme fermée n'a pas d'extrémité à prolonger
modify-combine-pick = Sélectionnez d'abord au moins deux formes dessinées fermées
modify-subtract-status = Soustraire : cliquez la forme dans laquelle découper celles sélectionnées (Échap termine)
modify-construction-on = Les prochaines formes dessinées sont de la géométrie de construction (K l'arrête).
modify-construction-off = Les prochaines formes dessinées sont des formes ordinaires.
modify-array-pick = Sélectionnez d'abord les formes dessinées à copier
modify-array-status = Réseau : réglez les copies sous Sélection, puis Créer (Échap termine)
modify-polar-status = Réseau circulaire : cliquez le centre, réglez les copies sous Sélection, puis Créer (Échap termine)
array-columns = Colonnes
array-rows = Rangées
array-dx = Espacement des colonnes
array-dy = Espacement des rangées
array-count = Nombre
array-center = Centre
array-angle = Angle
array-angle-hover = 360° répartit les copies régulièrement tout autour ; moins place la première et la dernière à ses extrémités ; négatif tourne dans le sens horaire
array-step = Pas
array-step-hover = D’une copie à la suivante, en X et en Y
array-rotate = Tourner les copies
array-create = Créer
arrange-align = Aligner
arrange-left = Côtés gauches alignés
arrange-centre = Centres alignés, horizontalement
arrange-right = Côtés droits alignés
arrange-top = Hauts alignés
arrange-middle = Milieux alignés, verticalement
arrange-bottom = Bas alignés
arrange-stock = Sur le brut
arrange-stock-hover = Aligner les formes sur les côtés ou le milieu du brut plutôt que les unes sur les autres
arrange-first-hover = La première forme choisie reste en place, les autres s’alignent sur elle
arrange-all-hover = Alignées sur le cadre qui les entoure toutes : aucune forme n’a été choisie en premier
arrange-distribute = Répartir
arrange-across = Écarts égaux horizontalement, la plus à gauche et la plus à droite restent en place
arrange-up = Écarts égaux verticalement, la plus basse et la plus haute restent en place

# Dessin > Cadre… (docs/specs/shape-library.md §5)
modify-frame-status = Cadre autour de la sélection : réglez-le sous Sélection, puis Ajouter (Échap termine)
modify-frame-size-status = Cadre à une taille : réglez-le sous Sélection, ou sélectionnez ce qu'il entoure (Échap termine)
frame-title = Cadre
frame-around = Autour de la sélection, centré sur elle.
frame-to-size = À une taille, centré sur le brut.
frame-margin = Marge
frame-margin-hover = Du rectangle de la sélection à la ligne la plus intérieure
frame-width = Largeur
frame-height = Hauteur
frame-corner = Coin
frame-corner-hover = La taille des coins : l'arrondi, l'entaille, le redan ou le chanfrein, la hauteur du haut ou du bas, le bombé de la plaque, le V de la bannière
frame-corner-auto = auto ({ $size })
frame-corner-auto-hover = La régler vous-même ; désactivé : un dixième du côté le plus court
frame-borders = Bordures
frame-gap = Écart
frame-gap-hover = Du contour à la première bordure, et entre les bordures
frame-layer = Calque
frame-border-layer = Calque des bordures
frame-size = { $width } × { $height }
frame-add = Ajouter
frame-kind-rectangle = Rectangle
frame-kind-rounded = Arrondi
frame-kind-notched = Encoché : coins creusés en quart de cercle
frame-kind-chamfered = Chanfreiné
frame-kind-oval = Ovale
frame-kind-arched = Haut en arche
frame-kind-plaque = Plaque : les petits côtés bombés vers l'extérieur
frame-kind-stepped = À redans : coins entaillés en carré
frame-kind-double-arch = Arqué en haut et en bas
frame-kind-gable = Pignon : haut en pointe
frame-kind-shield = Écu
frame-kind-banner = Bannière : extrémités fourchues
frame-kind-octagon = Octogone
frame-corners = Coins
frame-corners-sharp = Vifs
frame-corners-round = Arrondis
frame-corners-notch = Entaille
frame-corners-chamfer = Chanfrein
frame-corners-step = Redan
frame-border-corners = Coins des bordures
frame-border-corners-same = Comme le contour
frame-border-corners-hover = Les coins propres des lignes de bordure, au même écart ; comme le contour : elles suivent sa forme
frame-double = Lignes doubles
frame-double-hover = Chaque bordure en deux rainures, séparées par une arête aussi large qu'une rainure
frame-border-width = Largeur de rainure
frame-border-width-hover = Largeur de la rainure d'une bordure en surface (la largeur de la fraise en V à sa profondeur). La marge est mesurée jusqu'à son bord intérieur ; 0 : jusqu'à la ligne.
frame-live-title = Cadre
frame-live-follows = { $texts ->
    [0] Suit { $others ->
        [one] une forme
       *[other] { $others } formes
    } : redessiné quand elles changent.
    [one] Suit son texte : redessiné quand les mots, la police ou la taille changent.
   *[other] Suit { $texts } textes : redessiné quand ils changent.
}
frame-live-fixed = Dessiné à une taille.
frame-detach = Détacher
frame-detach-hover = Fait du cadre des formes simples qui ne suivent rien. Modifier une de ses formes à la main fait de même.
draw-status-rectangle-centre-start = Rectangle par son centre : cliquez le centre (grille { $grid }, Échap annule)
draw-status-ellipse-centre-start = Ellipse par son centre : cliquez le centre (grille { $grid }, Esc annule)
draw-status-rectangle-centre = Rectangle { $length } x { $width } : cliquez un coin (grille { $grid }, Échap annule)
draw-status-rectangle-aligned-start = Rectangle aligné : cliquez une extrémité d'un bord (grille { $grid }, Échap annule)
draw-status-rectangle-aligned-edge = Rectangle aligné, bord { $length } : cliquez l'autre extrémité du bord (grille { $grid }, Échap annule)
draw-status-rectangle-aligned = Rectangle aligné { $length } x { $width } : cliquez pour donner sa largeur, ou tapez-la (grille { $grid }, Échap annule)
draw-variant-rectangle-corners = Deux coins
draw-variant-ellipse-corners = Deux coins
draw-variant-rectangle-centre = Centre et coin
draw-variant-ellipse-centre = Centre et coin
draw-variant-rectangle-aligned = Aligné (trois points)
draw-circle-on-a-line = les trois points sont alignés : aucun cercle ne passe par eux
draw-status-circle-two-start = Cercle par deux points : cliquez une extrémité d'un diamètre (grille { $grid }, Échap annule)
draw-status-circle-two = Cercle de diamètre { $diameter } : cliquez l'autre extrémité du diamètre (grille { $grid }, Échap annule)
draw-status-circle-three-start = Cercle par trois points : cliquez un premier point du cercle (grille { $grid }, Échap annule)
draw-status-circle-three-second = Cercle par trois points : cliquez un deuxième point du cercle (grille { $grid }, Échap annule)
draw-status-circle-three = Cercle de rayon { $radius } : cliquez un troisième point du cercle (grille { $grid }, Échap annule)
draw-variant-circle-centre = Centre et rayon
draw-variant-circle-two = Deux points (un diamètre)
draw-variant-circle-three = Trois points
draw-no-size-arc = l'arc n'aurait aucune taille : tournez depuis le début
draw-status-arc-centre-start = Arc par son centre : cliquez le centre (grille { $grid }, Échap annule)
draw-status-arc-centre-radius = Arc de rayon { $radius } : cliquez son début (grille { $grid }, Échap annule)
draw-status-arc-centre = Arc de rayon { $radius }, { $angle }° : cliquez sa fin, ou tapez <angle ; tournez dans l'autre sens pour l'autre côté (grille { $grid }, Échap annule)
draw-status-polygon-side-start = Polygone par un côté : cliquez le centre (grille { $grid }, Échap annule)
draw-status-polygon-side = Polygone de { $flats } sur plats : cliquez le milieu d'un côté (grille { $grid }, Échap annule)
draw-status-polygon-edge-start = Polygone sur un bord : cliquez une extrémité d'un côté (grille { $grid }, Échap annule)
draw-status-polygon-edge = Polygone, côté { $length } : cliquez l'autre extrémité du côté ; le polygone est à sa gauche (grille { $grid }, Échap annule)
draw-variant-arc-three = Trois points
draw-variant-arc-centre = Centre, début, fin
draw-variant-polygon-corner = Centre et sommet
draw-variant-polygon-side = Centre et côté
draw-variant-polygon-edge = Sur un bord
draw-status-spline-start = Spline, { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: cliquez le premier point (grille { $grid }, Échap annule)
draw-status-spline = Spline, { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: cliquez le point suivant ; la courbe passe par chacun. Enter ou double-clic la termine ouverte, le premier point la ferme, Backspace retire le dernier point (grille { $grid }, Échap annule)
draw-spline-too-short = une spline a besoin d'au moins 2 points
modify-mirror-pick = Symétrie : cliquez les formes dessinées à symétriser (Ctrl ajoute), puis l'axe (Échap termine)
modify-mirror-first = Symétrie : cliquez le premier point de l'axe, ou une ligne droite qui servira d'axe (Échap termine)
modify-mirror-second = Symétrie : cliquez le second point de l'axe ; Maj le garde par pas de 15° (Échap termine)
modify-mirror-keep = Garder l'original
modify-mirror-keep-hover = Coché : ajoute des copies symétriques, et joint une moitié dont les extrémités sont sur l'axe à son image en une seule forme. Décoché : retourne les formes sur place
modify-scale-pick = Échelle : cliquez ce qu'il faut mettre à l'échelle (Ctrl ajoute), puis deux points (Échap termine)
modify-scale-first = Échelle : cliquez le premier point d'une longueur ; il reste où il est (Échap termine)
modify-scale-second = Échelle : cliquez le second point de la longueur ; Maj la garde par pas de 15° (Échap revient en arrière)
modify-scale-third = Échelle : tapez la nouvelle longueur et appuyez sur Entrée, ou cliquez un point à cette distance du premier (Échap revient en arrière)
modify-scale-done = Mis à l'échelle ×{ $factor }.
draw-no-size-slot-arc = la rainure en arc n'aurait pas de largeur, serait plus large que son rayon ne le permet, ou ses extrémités se toucheraient
draw-status-slot-arc-start = Rainure en arc : cliquez le centre de son arc (grille { $grid }, Échap annule)
draw-status-slot-arc-radius = Rainure en arc de rayon { $radius } : cliquez le début de sa ligne médiane (grille { $grid }, Échap annule)
draw-status-slot-arc-end = Rainure en arc de rayon { $radius }, { $angle }° : cliquez sa fin, ou tapez <angle ; tournez dans l'autre sens pour l'autre côté (grille { $grid }, Échap annule)
draw-status-slot-arc = Rainure en arc de largeur { $width } : cliquez pour donner sa largeur, ou tapez-la (grille { $grid }, Échap annule)
draw-variant-slot-straight = Droite (deux extrémités)
draw-variant-slot-arc = En arc (centre, extrémités, largeur)

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = Polyligne en cours, { $count ->
        [one] { $count } point
       *[other] { $count } points
    }, un arc de rayon { $radius } dans le prolongement du dernier côté : cliquez où il finit ; L trace des lignes, Entrée ou double-clic la termine ouverte, le premier point la ferme, Retour arrière enlève le dernier point (grille { $grid }, Échap annule)
draw-status-polyline-arc-first = Polyligne en cours, { $count ->
        [one] { $count } point
       *[other] { $count } points
    } : un arc a besoin d'un côté à prolonger, le premier côté est donc une ligne (commencez au bout d'une forme pour la prolonger) ; cliquez le point suivant (grille { $grid }, Échap annule)
