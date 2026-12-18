# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = tracé S{ $id }
shape-form-title-circle = Cercle S{ $id }
shape-form-title-rectangle = Rectangle S{ $id }
shape-form-title-polyline = Polyligne S{ $id }

# The drawing layer the shape is on.
shape-form-layer = Calque
shape-form-radius = Rayon
shape-form-length = Longueur (X)
shape-form-width = Largeur (Y)
shape-form-angle = Angle
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = Fermée
shape-form-closed-checkbox = retour au premier point
shape-form-start-direction = Direction de départ
shape-form-end-direction = Direction d'arrivée
shape-form-direction-automatic = automatique
shape-form-direction-set = Fixer
shape-form-direction-set-hover = Donner à cette extrémité sa propre direction, à partir de celle qu'elle a maintenant (degrés, 0 = +X, sens antihoraire)
shape-form-direction-auto = Auto
shape-form-direction-auto-hover = Revenir à la direction que donne son morceau d'extrémité
shape-form-direction-along = Le long de ce qui la touche
shape-form-direction-along-hover = Prolonger sans angle la ligne, l'arc, la polyligne ou la spline qui finit en ce point
shape-form-directions-dropped = Fermée, la spline n'a plus d'extrémités : ses directions sont retirées
# Del is the keyboard key.
shape-form-delete = Supprimer la forme  (Del)
shape-form-delete-hover = Les opérations qui l'utilisent sont signalées jusqu'à ce que leur géométrie soit choisie à nouveau

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = Sur le canevas : glisser un carré déplace un point (Shift : pas de 15°) · Ctrl+clic sur des carrés en choisit plusieurs, en glisser un les déplace ensemble · glisser une ligne (ou sa poignée ronde au milieu) déplace ce segment · Ctrl+glisser y insère un point · Shift+glisser courbe le segment en arc (bombé) · le cadre en pointillés la déplace, la tourne et la met à l'échelle · Alt : sans accrochage

shape-form-corner-radius = Rayon des coins
shape-form-corner-radius-hover = Arrondit les quatre coins ; au plus la moitié du petit côté. Négatif : des gorges, chaque coin enlevé par un arc centré sur lui
# A button that sets the corner radius back to 0.
shape-form-reset = Réinitialiser
shape-form-sharp-corners = Coins vifs
# The centre point of a circle or rectangle.
shape-form-centre = Centre

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = Bombé
shape-form-bulge-hover = Courbure du segment vers le point suivant : 0 droit, 1 un demi-cercle (sens anti-horaire), -1 dans l'autre sens
shape-form-insert-point = Insérer un point après celui-ci
shape-form-delete-point = Supprimer ce point

# An imported shape (from a DXF) can't be edited.
shape-form-imported = Forme S{ $id } (importée, lecture seule)
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = Calque { $layer }, { $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = entité
shape-form-position = Position
shape-form-position-hover = Le point choisi du cadre qui l’entoure (le coin inférieur gauche au départ) ; saisir une valeur l’y déplace
shape-form-relative = Relatif
shape-form-relative-hover = Coché : les valeurs saisies déplacent la sélection d’autant. Décoché : elles placent le point choisi de son cadre
shape-form-anchor-hover = Cliquez un point du cadre autour de la sélection : un coin, le milieu d’un côté ou le centre. X et Y sont ceux de ce point
shape-form-size = Taille
shape-form-size-hover = La largeur et la hauteur du cadre autour ; une valeur tapée met à l'échelle autour du milieu du cadre
shape-form-keep-proportions = Garder les proportions
shape-form-keep-proportions-hover = Coché : une nouvelle largeur ou hauteur met à l'échelle uniformément. Décoché : étire dans un seul sens ; les cercles deviennent alors des ellipses, les arcs des polylignes qui suivent la courbe étirée, et les rayons d'angle restent
shape-form-keep-sides-hover = Coché : une nouvelle longueur change la largeur dans la même proportion, et une nouvelle largeur la longueur
shape-form-turn = Tourner
shape-form-turn-ccw-hover = Un quart de tour dans le sens anti-horaire autour du milieu de son cadre
shape-form-turn-cw-hover = Un quart de tour dans le sens horaire autour du milieu de son cadre
shape-form-turn-by = de{" "}
shape-form-turn-by-hover = Saisissez un angle et appuyez sur Entrée pour la tourner d'autant (sens anti-horaire ; négatif : sens horaire)
shape-form-name = Nom
shape-form-name-hover = Son nom dans le Navigateur ; vide : affichée par son numéro
shape-form-title-slot = Rainure S{ $id }
shape-form-title-polygon = Polygone S{ $id }
shape-form-sides = Côtés
shape-form-polygon-radius = Rayon
shape-form-polygon-radius-hover = Du centre à un sommet
shape-form-across-flats = Sur plats
shape-form-across-flats-hover = D'un côté au côté opposé (deux fois la distance du centre au milieu d'un côté) ; le changer change le rayon
shape-form-title-star = Étoile S{ $id }
shape-form-star = Étoile
shape-form-star-checkbox = Coins intérieurs entre les pointes
shape-form-star-hover = Une étoile : un coin intérieur entre deux pointes. Décoché, un polygone régulier aux mêmes pointes
shape-form-points = Pointes
shape-form-inner = Rayon intérieur
shape-form-inner-hover = La distance des coins entre les pointes au centre ; inférieure au rayon
shape-form-ratio = Rapport
shape-form-ratio-hover = Le rayon intérieur en part du rayon : 0,382 l'étoile classique à cinq branches. Changer le rayon le garde
shape-form-polygon-angle = Angle
shape-form-polygon-angle-hover = Où pointe le premier sommet, dans le sens antihoraire depuis +X
shape-form-title-spline = Spline S{ $id }
shape-form-title-ellipse = Ellipse S{ $id }
shape-form-corner-radius-column = Rayon
shape-form-corner-radius-column-hover = Un rayon à un coin l'arrondit d'un arc tangent aux deux côtés ; le point reste au coin vif. 0 : vif. Négatif : une gorge, le coin enlevé par un arc de cette taille centré sur lui (entre côtés droits)
shape-form-corner-radius-none = Pas de coin à arrondir ici : les côtés se raccordent sans angle, ou continuent tout droit ou repartent en arrière
shape-form-corners = Coins
shape-form-each-corner = Chaque coin
shape-form-each-corner-hover = Coché : un rayon par coin, numérotés dans le sens antihoraire depuis le premier (pour un rectangle : depuis le coin inférieur gauche à 0°). Décoché : un rayon pour tous les coins
