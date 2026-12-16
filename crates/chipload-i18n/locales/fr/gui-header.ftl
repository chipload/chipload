# The header: the top bar and the ribbon of grouped buttons (crates/chipload-gui/src/app/header.rs).

# Export's hover text. $count is the number of parts that are cut (always more than one),
# $part the name of the part the preview shows.
header-export-hover = Enregistrer le G-code vérifié
header-export-hover-parts = Enregistrer le G-code vérifié de chaque pièce usinée ({ $count } pièces)
header-export-hover-parts-shown = Enregistrer le G-code vérifié de chaque pièce usinée ({ $count } pièces) ; l'aperçu ne montre que « { $part } »
header-export-generating-hover = Enregistrer le G-code une fois calculé
header-export-first-hover = Calculer d'abord

# The top bar's icon buttons.
header-open-hover = Ouvrir un projet
header-save-hover = Enregistrer le projet
header-undo = Annuler
header-redo = Rétablir
# The colour theme button: what is set now, a click goes on to the next.
header-theme-system-hover = Thème de couleurs : selon le système. Cliquer pour le suivant.
header-theme-light-hover = Thème de couleurs : clair. Cliquer pour le suivant.
header-theme-dark-hover = Thème de couleurs : sombre. Cliquer pour le suivant.

# The tab with the open project's file name.
header-new-project = Nouveau projet
header-tab-unsaved-hover =
    { $path }
    Modifications non enregistrées
header-tab-not-saved-hover = Pas encore enregistré

# The ribbon's groups: their captions (shown in capitals) open the menu of the same name.
header-group-file = Fichier
header-group-draw = Dessiner
header-group-operation = Opération
# FILE: short words under icons.
header-new = Nouveau
header-new-hover = Un nouveau projet ou une enseigne, un dessin importé ou un projet ouvert : les choix de l'écran d'accueil
header-open = Ouvrir
header-import = Importer
header-import-hover = Nouveau projet à partir d'un DXF ou SVG
header-save = Enregistrer

# DRAW: short words under icons, and what each does.
header-circle = Cercle
header-circle-hover = Dessiner un cercle : centre, puis un point du cercle
header-rectangle = Rectangle
header-rectangle-hover = Dessiner un rectangle : deux coins opposés
header-polyline = Polyligne
header-polyline-hover = Dessiner une polyligne : cliquer les points
header-text = Texte
header-text-hover = Écrire un texte : cliquer là où il commence, puis le saisir dans Propriétés
header-sign = Enseigne
header-sign-hover = Nouvelle enseigne… : les mots, un cadre, le style et les outils dans un seul dialogue ; l'enseigne est dessinée et chaque opération qui la taille est ajoutée
header-two-sided = Recto verso
header-two-sided-hover = Recto verso… : un verso pour la planche, retournée, avec des goupilles pour la remettre exactement en place, dans un seul dialogue
header-image = Image
header-image-hover = Vectoriser une image en formes, pour une gravure en V ou un suivi de tracé
header-add-dxf = DXF/SVG
header-add-dxf-hover = Un DXF ou SVG dans ce projet, à côté de l'existant : placé et mis à jour séparément
# "FILE > Import": the ribbon group FILE and its Import button.
header-add-dxf-first-hover = Importez d'abord un DXF ou SVG (FICHIER > Importer)
header-model = Modèle 3D
header-model-hover = Un modèle STL pour un relief, dans ce projet (ou un nouveau)
# OPERATION: "Follow" is the short word under the icon for a Follow path operation.
header-follow = Suivi
# $operation is what the operation does (a hover text of its own).
header-needs-selection-hover = { $operation }. Sélectionnez d'abord des formes.
header-select-shapes-first = Sélectionnez d'abord des formes
header-new-profile = Nouveau contour
header-new-pocket = Nouvelle poche
header-new-vcarve = Nouvelle gravure en V
header-new-follow-path = Nouveau suivi de tracé
header-new-chamfer = Nouveau chanfrein
header-new-holes = Nouveaux perçages
header-new-surface = Nouveau surfaçage
header-new-relief = Nouveau relief

# LIBRARY
header-machines = Machines
header-relief = Relief
header-relief-hover = Un relief d'un modèle 3D en une étape : tourné, coupé, dimensionné, ébauché, avec son fond ou son détourage
header-tool-library = Bibliothèque d'outils

# VIEW
header-measure = Mesurer
header-measure-hover = Deux clics donnent la distance, ΔX, ΔY et l'angle. Le résultat s'affiche dans la barre du canevas.

# Generate and Export at the ribbon's right end.
header-export = Exporter
header-cancel = Annuler
header-cancel-hover = Arrêter le calcul
header-generate = Calculer
header-generate-hover = Calculer les parcours d'outil, écrire et vérifier le G-code
# Generate is greyed out: the project has no operations yet.
header-generate-no-operations = Rien à calculer pour l'instant : sélectionnez des formes, puis ajoutez une opération (Contour, Poche, …)
header-arc = Arc
header-arc-hover = Dessiner un arc : début, fin, puis un point par où il passe
header-slot = Rainure
header-slot-hover = Dessiner une rainure : les centres de ses extrémités, puis sa largeur
header-polygon = Polygone
header-polygon-hover = Dessiner un polygone régulier : le centre, puis un sommet (le nombre de côtés dans la barre d'état)
header-group-modify = Modifier
header-group-wizards = Assistants
header-offset = Décaler
header-offset-hover = Une forme à distance des formes sélectionnées : placez-vous du côté voulu, cliquez ou tapez la distance
header-fillet = Congé
header-fillet-hover = Arrondir un coin de toute forme dessinée par un arc : cliquez le coin, sans sélectionner la forme d'abord (il est marqué quand le curseur est proche) ; Maj+clic arrondit chaque coin. Un rayon négatif l'entaille vers l'intérieur autour du coin : une gorge
header-chamfer = Chanfrein
header-chamfer-hover = Couper un coin de toute forme dessinée en ligne droite : cliquez le coin, sans sélectionner la forme d'abord (il est marqué quand le curseur est proche) ; Maj+clic coupe chaque coin. Pour un arc vers l'intérieur autour du coin, utilisez Congé avec un rayon négatif (une gorge)
header-trim = Ajuster
header-trim-hover = Enlever le morceau d'une forme dessinée sous le curseur, jusqu'aux formes qui la croisent : cliquez le morceau
header-extend = Prolonger
header-extend-hover = Prolonger l'extrémité droite d'une forme ouverte jusqu'à la forme suivante : cliquez près de l'extrémité
header-break = Couper
header-break-hover = Couper une forme dessinée au point cliqué : une forme ouverte en deux, une fermée s'ouvre là
header-union = Union
header-union-hover = Réunir les formes fermées sélectionnées en une seule : tout ce que l'une d'elles couvre
header-subtract = Soustraire
header-subtract-hover = Découper les formes fermées sélectionnées dans la forme que vous cliquez ensuite
header-intersect = Intersection
header-intersect-hover = Garder ce que toutes les formes fermées sélectionnées couvrent
header-array = Réseau
header-array-hover = Copies des formes dessinées sélectionnées en grille : colonnes, rangées et espacement sous Sélection
header-polar-array = Réseau circulaire
header-polar-array-hover = Copies des formes dessinées sélectionnées autour d'un centre que vous cliquez : nombre et angle sous Sélection
header-new-flute = Nouvelle cannelure
header-new-pattern = Nouveau motif
header-new-prism = Nouveau prisme
header-new-moulding = Nouvelle moulure
header-rectangle-centre-hover = Dessiner un rectangle : son centre, puis un coin
header-ellipse = Ellipse
header-ellipse-hover = Dessiner une ellipse : deux coins du cadre qui la contient
header-ellipse-centre-hover = Dessiner une ellipse : son centre, puis un coin de son cadre
header-rectangle-aligned-hover = Dessiner un rectangle : les deux extrémités d'un bord, puis sa largeur
header-variants-hint = La flèche, ou un clic droit : d'autres façons de le dessiner
header-circle-two-hover = Dessiner un cercle : les deux extrémités d'un diamètre
header-circle-three-hover = Dessiner un cercle : trois points du cercle
header-arc-centre-hover = Dessiner un arc : son centre, son début, puis sa fin
header-polygon-side-hover = Dessiner un polygone régulier : le centre, puis le milieu d'un côté (sur plats)
header-polygon-edge-hover = Dessiner un polygone régulier : les deux extrémités d'un côté ; il est à sa gauche
header-spline = Spline
header-spline-hover = Dessiner une spline : cliquez les points par lesquels passe une courbe lisse
header-mirror = Symétrie
header-mirror-hover = Symétriser les formes dessinées sélectionnées par rapport à un axe : cliquez ses deux points, ou une ligne droite comme un axe central
header-scale = Mettre à l'échelle
header-scale-hover = Mettre la sélection à l'échelle d'après une longueur : cliquez deux points, puis tapez la longueur que doit avoir leur distance, ou cliquez un troisième point à cette distance. Le premier point reste
header-slot-arc-hover = Dessiner une rainure en arc : le centre de son arc, le début et la fin de sa ligne médiane, puis sa largeur
