# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = Langue
menu-language-system = Système
menu-language-review = { $language } (relecture souhaitée)
# File menu.
menu-new-project = Nouveau…
menu-open = Ouvrir…
menu-open-recent = Ouvrir un récent
# Empties the list of recent projects.
menu-clear-list = Vider la liste
menu-import-dxf = Importer un DXF, SVG ou STL…
menu-import-image = Importer une image…
menu-import-image-hover = Vectoriser une image en formes, pour la gravure en V
menu-open-path = Ouvrir un chemin…
menu-import-image-path = Importer une image depuis un chemin…
menu-several-dxfs = Plusieurs fichiers de dessin : mettez-en un à jour depuis le Navigateur (clic droit dessus)
menu-add-dxf = Ajouter un DXF ou SVG au projet…
menu-add-dxf-hover = Un DXF ou SVG dans ce projet, à côté de l'existant : placé et mis à jour séparément
menu-add-dxf-path = Ajouter un DXF ou SVG depuis un chemin…
menu-save = Enregistrer
menu-save-as = Enregistrer sous…
menu-save-path = Enregistrer vers un chemin…
menu-export = Exporter le G-code
menu-export-as = Exporter le G-code sous…
menu-export-all = Exporter tous les montages…
menu-export-all-hover = Le G-code et la fiche de réglage de chaque montage d’un coup, nommés -S1, -S2 … ; rien n’est écrit tant que chaque montage n’est pas calculé
menu-export-path = Exporter le G-code vers un chemin…
menu-export-dxf = Exporter le dessin en DXF…
menu-export-dxf-hover = Les formes affichées sur le canevas, sur leurs calques, pour une découpe laser, un logiciel de CAO ou un devis
menu-construction = Construction
menu-construction-hover = Géométrie de construction : affichée en pointillés et accrochable, mais jamais usinée. Pour des lignes et cercles guides
menu-toggle-construction = Géométrie de construction oui ou non
menu-quit = Quitter

# Edit: undo, and the selected drawn shapes.
menu-undo = Annuler
menu-redo = Rétablir
menu-only-drawn = Formes dessinées seulement ; les formes importées ne changent qu'avec leur fichier
menu-copy = Copier
menu-paste = Coller
menu-mirror-left-right = Miroir gauche–droite
menu-mirror-up-down = Miroir haut–bas
menu-mirror-hover = Retourner les formes dessinées sélectionnées autour du milieu de leur boîte
menu-delete-shapes = Supprimer
menu-delete-shapes-hover = Supprime la sélection : des formes dessinées, ou un texte, une image ou un DXF en entier ; une forme isolée d'un dessin importé ne change qu'avec son fichier
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = Copier la sélection

# Job menu.
menu-cancel-generation = Annuler le calcul
menu-generate = Calculer

# View menu.
menu-fit-view = Ajuster la vue
menu-top-view = Vue de dessus
menu-measure = Mesurer
menu-measure-hover = Deux clics donnent la distance, ΔX, ΔY et l'angle
menu-3d-view = Vue 3D
menu-z-scale = Échelle Z en 3D
menu-reverse-orbit = Inverser la rotation gauche-droite en 3D
menu-reverse-orbit-hover = Un glissement à gauche ou à droite déplace la vue autour du modèle, comme Chipload le faisait avant, au lieu de tourner le modèle avec la souris
menu-sim-detail = Détail de la simulation
menu-sim-detail-normal = Normal
menu-sim-detail-fine = Fin
menu-sim-detail-hover = Fin : des cellules plus petites, jusqu'à 16 millions, donc la simulation prend jusqu'à dix fois plus de temps. En 3D, zoomez pour voir le détail.
menu-show-grid = Afficher la grille
menu-snap = Accrocher à la grille et aux formes
menu-show-grid-hover = Lignes sur la grille d'accrochage, une plus marquée toutes les dix
menu-show-rulers = Afficher les règles
menu-show-rulers-hover = Des règles en haut et à gauche du canevas en vue de dessus : coordonnées du dessin, le curseur marqué
menu-show-turn-axis = Afficher l'axe de retournement
menu-show-turn-axis-hover = La ligne autour de laquelle une planche usinée des deux côtés est retournée, en tirets sur la planche
menu-show-legend = Afficher la légende
menu-fold-panels = Masquer les panneaux
menu-open-panels = Afficher les panneaux
menu-panels-hover = Le plus grand canevas : tous les panneaux masqués, puis remis comme avant
menu-panels = Panneaux
menu-reset-layout = Réinitialiser la disposition
menu-reset-layout-hover = Les panneaux à leur place de départ : le Navigateur à gauche, Propriétés et Formes à droite, le Rapport en bas
menu-auto-update = Mettre à jour le parcours automatiquement
menu-auto-update-hover = Calculer tout seul une demi-seconde après chaque modification
menu-show-toolpath = Afficher le parcours
menu-show-toolpath-hover = Masquer le parcours d'outil pour voir le dessin ou le brut simulé
menu-show-drawing = Afficher le dessin
menu-show-drawing-hover = Masquer le dessin pour voir le brut ou le parcours d'outil seul
menu-show-images = Afficher les images
menu-show-images-hover = Les images vectorisées en formes, en transparence sur le brut
# The stock: the material being cut, as the simulation shows it.
menu-simulate = Simuler
menu-simulation-hint = Afficher le brut tel que le programme le laisse : chaque mouvement usiné avec la forme de l'outil (plus foncé = plus profond ; rouge = sous le brut). Affichage seulement.
# The unit's name, as a choice next to "mm".
menu-units-inch = pouce
# Draw menu.
menu-draw-circle = Cercle
menu-draw-rectangle = Rectangle
menu-draw-ellipse = Ellipse
menu-draw-polyline = Polyligne
menu-draw-text = Texte
menu-draw-text-hover = Écrire un texte, puis cliquer là où il commence
menu-draw-frame = Cadre…
menu-draw-frame-hover = Un cadre pour une enseigne : autour de la sélection ou à une taille, avec bordures
menu-frame-selection = Cadre autour de la sélection…
menu-frame-selection-hover = Un cadre autour des formes sélectionnées, seulement dessiné : aucune opération. ASSISTANTS > Enseigne crée une enseigne complète
menu-wizard-sign = Nouvelle enseigne…
menu-wizard-sign-hover = Une enseigne entière en une étape : les mots, un cadre qui les suit et chaque opération qui la taille
menu-wizard-two-sided = Recto verso…
menu-wizard-two-sided-hover = Un verso pour la planche avec ses goupilles en une étape, ou le verso existant modifié
menu-wizard-relief = Relief…

# Help menu.
menu-user-guide = Guide de l'utilisateur
menu-shortcuts = Raccourcis clavier
menu-about = À propos et licences

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = pièce { $part } sur { $count }
menu-status-all-parts = toutes les pièces
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = cycle { $time }
menu-status-time-hover = Temps de cycle estimé (le rapport donne le détail)
menu-status-active-part = pièce active : { $name }
menu-status-active-part-hover = Les nouvelles opérations vont dans la pièce active (Navigateur, clic droit sur une pièce)
menu-status-units-hover = Les longueurs sont affichées dans ces unités (Vue > Unités)
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = grille { $step }
menu-status-grid-hover = Le pas de la grille : les clics en dessinant s'y accrochent (G la masque)
menu-status-post-hover = Le post-processeur (Machine)
# Pieces in all, from every part that is cut.
menu-status-pieces = { $count ->
    [one] { $count } exemplaire
   *[other] { $count } exemplaires
}
menu-status-copies = { $count ->
    [one] usinée une fois
   *[other] usinée { $count } fois
}
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = (coord. pièce X { $x }  Y { $y })
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — accroché à { $target }
menu-generating = Calcul…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = Glissement vers ({ $x }, { $y }){ $snapped } (Alt : sans accrochage ; Shift : pas de 15° ; sur un segment, Ctrl insère un point, Shift le courbe)
menu-dragging-instance = Déplacement de l'instance (Shift : pas de 15° ; Échap la remet en place)
menu-status-hint = [Espace+glisser] déplace la vue · un [clic] sélectionne un dessin, une image, un texte ou un groupe entier · [double-clic] un contour · [Ctrl+clic] ajoute ou laisse de côté · [Esc] désélectionne
menu-status-simulate-hint = Simuler : [glisser] pour déplacer (3D : pivoter) · cliquer le numéro d'une opération l'ouvre · [F6] revient à Modifier
menu-join-ends = Joindre les extrémités…
menu-join-ends-hover = Joindre en une seule les polylignes dessinées ouvertes dont les extrémités se touchent presque : celles sélectionnées, ou toutes si aucune ne l'est
menu-join-ends-disabled-hover = Il n'y a aucune forme dessinée. Les formes d'un DXF peuvent être jointes une fois celui-ci décomposé (clic droit dessus dans le Navigateur).
menu-draw-arc = Arc
menu-draw-slot = Rainure
menu-draw-polygon = Polygone
menu-polygon-sides = Côtés
menu-polygon-star = Étoile
menu-polygon-star-hover = Dessiner une étoile : un coin intérieur entre deux pointes ; Côtés devient le nombre de pointes
menu-polygon-inner = Intérieur
menu-polygon-inner-hover = La distance des coins intérieurs au centre, en part du rayon : 0,382 l'étoile classique à cinq branches, 0,5 une étoile épaisse, 0,2 une fine
menu-modify-offset = Décaler
menu-modify-fillet = Congé
menu-modify-chamfer = Chanfrein
menu-modify-trim = Ajuster
menu-modify-extend = Prolonger
menu-modify-break = Couper
menu-modify-union = Union
menu-modify-subtract = Soustraire
menu-modify-intersect = Intersection
menu-modify-array = Réseau
menu-modify-polar-array = Réseau circulaire

menu-bar-file = Fichier
menu-bar-edit = Édition
menu-bar-view = Vue
menu-bar-draw = Dessiner
menu-bar-modify = Modifier
menu-bar-operation = Opération
menu-bar-wizards = Assistants
menu-bar-library = Bibliothèque
menu-bar-help = Aide
menu-preferences = Préférences…
menu-preferences-hover = Préférences dans le Navigateur, sous la Bibliothèque : unités, langue, thème de couleurs, fiche de réglage, mise à jour automatique
menu-draw-spline = Spline
menu-modify-mirror = Symétrie par rapport à un axe
menu-modify-scale = Mettre à l'échelle d'après une longueur
menu-polyline-radius = Rayon
menu-polyline-radius-hover = Chaque coin de la polyligne dessinée est arrondi de ce rayon (0 : vif) ; un coin aux côtés trop courts reçoit le plus grand qui tient
menu-polyline-line = Ligne
menu-polyline-line-hover = Les côtés suivants sont des lignes droites
menu-polyline-arc = Arc
menu-polyline-arc-hover = Les côtés suivants sont des arcs, chacun dans le prolongement du précédent sans angle ; le clic fixe sa fin

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = Couper
edit-menu-paste-here-hover = Coller ici les formes copiées, centrées
edit-menu-layer = Calque
edit-menu-new-layer = Nouveau calque…
edit-menu-new-layer-hover = Saisissez un nom et appuyez sur Entrée : les formes dessinées sélectionnées vont sur ce calque
edit-menu-layer-moved = { $count ->
    [one] La forme est maintenant sur le calque « { $layer } ».
   *[other] { $count } formes sont maintenant sur le calque « { $layer } ».
}
edit-menu-layer-refused = Impossible de changer le calque
edit-menu-properties = Propriétés
edit-menu-properties-hover = Afficher la sélection dans le panneau Propriétés
edit-menu-delete-points = { $count ->
    [one] Supprimer le point
   *[other] Supprimer { $count } points
}
edit-menu-start-here = Commencer la coupe ici
edit-menu-start-here-hover = Chaque opération qui usine ce contour commence à ce point
edit-menu-start-here-disabled-hover = Aucune opération avec point de départ n’usine ce contour
edit-menu-delete-segment = Supprimer le segment
edit-menu-delete-segment-hover = Retire ce segment : à une extrémité la polyligne raccourcit, au milieu elle devient deux, une fermée s'ouvre ici
edit-menu-delete-segment-disabled-hover = Clic droit sur un segment d'une polyligne. Un rectangle, polygone, cercle ou ellipse demande d'abord Créer des points modifiables
edit-menu-segment-deleted = Segment de S{ $id } supprimé
edit-menu-segment-split = S{ $id } est maintenant en deux : S{ $new } est le nouveau morceau
edit-menu-points-least = La forme a besoin d’au moins { $least } points : les supprimer en laisserait moins
edit-menu-points-deleted = { $count ->
    [one] Point supprimé.
   *[other] { $count } points supprimés.
}
edit-menu-points-refused = Impossible de supprimer les points
edit-menu-started-here = La coupe commence maintenant à ce point.
edit-menu-make-points = Créer des points modifiables
edit-menu-make-points-hover = Transforme la forme en polyligne dont vous pouvez déplacer, ajouter et supprimer les points ; elle garde son numéro, ses opérations la coupent toujours
edit-menu-points-made = S{ $id } est maintenant une polyligne : faites glisser ses points ou modifiez-les dans son formulaire
edit-menu-points-not-made = Impossible de créer des points modifiables
