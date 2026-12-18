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
job-problem-at = { $path } : { $problem }
# A problem of an operation after its label ("Operation 3 (Outline): …").
job-operation-problem = { $label } : { $problem }
# A shape's problem: $at is its place (drawing.shapes.4), $id its number (S7), $problem
# the problem with its field ("radius: must be …").
job-shape-problem = { $at } (S{ $id }).{ $problem }
# Operations by their number, and with the name the user gave them.
job-operation-label = Opération { $number }
job-operation-label-named = Opération { $number } ({ $name })
# A rest pass of a pocket: $number is the pocket's and the pass's, as "3.1".
job-operation-label-rest = Opération { $number } (reprise)
job-operation-label-named-rest = Opération { $number } ({ $name }, reprise)
job-operation-label-floor = Opération { $number } (fond)
job-operation-label-named-floor = Opération { $number } ({ $name }, fond)
job-operation-label-roughing = Opération { $number } (ébauche)
job-operation-label-named-roughing = Opération { $number } ({ $name }, ébauche)
job-operation-label-smoothing = Opération { $number } (lissage)
job-operation-label-named-smoothing = Opération { $number } ({ $name }, lissage)
# The kinds of tools, alone and with their article, inside other messages.
job-tool-type = { $type ->
    [drill] foret
    [ballnose] fraise boule
    [vbit] fraise en V
   *[endmill] fraise
}
job-tool-type-article = { $type ->
    [drill] un foret
    [ballnose] une fraise boule
    [vbit] une fraise en V
   *[endmill] une fraise
}

## Rules for any value

job-must-be-positive = doit être supérieur à 0, reçu { $got }
job-must-be-positive-number = doit être un nombre positif, reçu { $got }
job-vcarve-passes = doit être un nombre entier de 1 à { $most }, reçu { $got }
job-vcarve-step-down = doit être d’au moins { $least }, soit { $most } passes au plus, reçu { $got }
job-vcarve-ignore-kinks = doit être de 0 à { $most } degrés, reçu { $got }
job-vcarve-plug-start = doit être plus grand que la profondeur de départ ({ $start }) et plus petit que la profondeur finale ({ $end }), reçu { $got }
job-vcarve-plug-kinks = doit être 0 pour le bouchon d’une marqueterie, pour qu’il épouse sa poche dans chaque coin, reçu { $got }
job-must-be-more-than-0 = doit être plus grand que 0, reçu { $got }
job-must-be-0-or-more = doit être 0 ou plus, reçu { $got }
job-pattern-between = l'angle entre les deux séries de lignes doit être supérieur à 0° et au plus 90°, reçu { $got }°
job-through-stale = traverse le brut, donc se termine à { $depth }
job-stock-fit-needs-centred = un brut qui s'ajuste au dessin doit être centré dessus (stock.origin: drawing)
job-must-be-1-or-more = doit être 1 ou plus
job-must-be-at-least-1 = doit être au moins 1
job-must-not-be-empty = ne doit pas être vide
job-must-be-finite = doit être fini
# $got is an angle in radians, without a unit.
job-must-be-finite-got = doit être fini, reçu { $got }
# $got is a value that isn't a number (NaN, inf).
job-must-be-number = doit être un nombre, reçu { $got }
# Two lengths without their unit.
job-must-be-numbers = doivent être des nombres, reçu ({ $x }, { $y })
job-xy-must-be-numbers = x et y doivent être des nombres, reçu ({ $x }, { $y })
# $id is a number given to two things of the same kind.
job-id-twice = { $id } est utilisé deux fois
job-frame-shape-twice = la forme { $id } appartient à deux cadres
# Unitless numbers.
job-more-than-0-at-most = doit être plus grand que 0 et au plus { $most }, reçu { $got }
job-path-blend-range = doit être de 0 à { $most }, reçu { $got }
job-rotation-range = doit être au moins 0 et moins de 360 degrés, reçu { $got }
job-angle-below-180 = doit être plus grand que 0 et moins de 180 degrés, reçu { $got } degrés
job-ramp-angle-range = doit être plus grand que 0 et au plus 30 degrés, reçu { $got } degrés
job-flank-angle-range = doit être plus grand que 0 et au plus 90 degrés, reçu { $got } degrés

## Instances and grids of them

job-copies-per-side = doit aller de 1 à { $most }, reçu { $got }
job-copies-too-many = au plus { $most } instances en tout, reçu { $got }
job-copies-pitch-zero = ne doit pas être 0 avec plus d'une case dans ce sens

## Pictures and texts

# A picture setting's range in pixels; numbers without unit.
job-image-range-px = doit aller de { $low } à { $high } px, reçu { $got } px
# A picture setting's range as an area in square millimetres; numbers without unit.
job-image-range-area = doit aller de { $low } à { $high } mm², reçu { $got } mm²
# A length's range: $low is a number alone, $high and $got have their unit.
job-image-range-length = doit aller de { $low } à { $high }, reçu { $got }
# "auto" is written in the project file as it is.
job-image-threshold = doit aller de 1 à 254 ou être "auto", reçu { $got }
job-image-missing = l'image est manquante
job-model-missing = le fichier du modèle manque
job-model-keep = doit être supérieur à 0 et au plus 1 (la part du modèle gardée depuis le haut), reçu { $got }
job-model-picture-up = un modèle image est vu de dessus : le haut doit être z
job-model-picture-range = doit être entre { $low } et { $high }, vaut { $got }
job-text-empty = est vide : écrivez quelque chose à usiner
job-text-height = doit être plus grande que 0 et au plus { $most }, reçu { $got }
# $heights is a number of text heights, $most that as a length.
job-text-spacing = doit être au plus { $heights } hauteurs dans un sens ou l'autre ({ $most }), reçu { $got }
job-text-along-and-arc = suit à la fois une forme et un arc : n'en donnez qu'un
job-text-along-no-shape = il n'y a pas de forme dessinée { $id } à suivre

## The drawing

# next_shape_id is a field of the project file.
job-shape-id-range = doit être entre 1 et next_shape_id - 1 ({ $most }), reçu { $got }
# drawing.images, drawing.dxfs and drawing.texts are places in the project file; $id is
# a number.
job-no-image = aucune image { $id } dans drawing.images
job-image-untraced = l'image { $id } est un fond et n'a pas de formes
job-no-model = aucun modèle { $id } dans drawing.models
job-relief-stepover = doit valoir au plus { $most } de l'outil, vaut { $got }
job-relief-allowance = doit valoir 0 ou plus, vaut { $got }
job-relief-smoothing-alone = une passe de lissage suit la surface en une fois : il lui faut avant elle la passe d'ébauche du relief, activée ; ajoutez ou activez l'ébauche, ou désactivez le lissage
job-relief-ramp = doit être entre { $least }° et 90°, vaut { $got }°
job-relief-rim-corner = doit être entre 0 et la largeur du bord ({ $width }), vaut { $got }
job-relief-rim-hull = doit être entre 0 (le contour tel quel) et 1 (son enveloppe convexe), vaut { $got }
job-no-dxf = aucun DXF { $id } dans drawing.dxfs
job-no-text = aucun texte { $id } dans drawing.texts
job-no-group = pas de groupe { $id } dans drawing.groups
job-group-empty = un groupe contient au moins une forme ou un texte
job-group-not-drawn = la forme { $shape } n'est pas dessinée : seuls les formes dessinées et les textes se groupent
job-group-shape-twice = la forme { $shape } est dans deux groupes
job-group-text-twice = le texte { $text } est dans deux groupes
job-shape-one-source = une forme vient d'une seule image, d'un seul DXF ou d'un seul texte, pas de plusieurs
job-path-no-segments = une forme a besoin d'au moins un segment
job-segment-not-finite = les coordonnées doivent être finies et les rayons positifs
job-corner-radius-tiny = 0 pour des coins vifs, ou au moins { $least }, reçu { $got }
job-corner-radius-too-large = au plus { $most }, la moitié du plus petit côté, reçu { $got }
# $closed is "closed" or "open".
job-polyline-points = { $closed ->
    [closed] une polyligne fermée
   *[open] une polyligne ouverte
} a besoin d'au moins { $least } points, reçu { $got }
# $tolerance is a length.
job-point-on-previous = est sur le point précédent (à moins de { $tolerance })
job-bulges-count = un par segment, { $wanted } pour cette polyligne, reçu { $got }
job-bulge-range = doit être entre -1 et 1 (au plus un demi-cercle), reçu { $got }

## Machine and tools

# Two lengths without their unit.
job-work-zero-not-finite = x et y doivent être finis, reçu { $x }, { $y }
job-tip-diameter = doit être 0 ou plus et inférieur au diamètre ({ $diameter }), reçu { $got }
job-tapered-ball-needs-tip = une fraise boule conique a besoin du diamètre de sa boule à la pointe (tip_diameter)
job-tool-corner-radius-too-large = doit être inférieur à la moitié du diamètre ({ $diameter }), reçu { $got } : un outil arrondi à la moitié de son diamètre est une fraise boule, choisissez Fraise boule comme type
job-tool-corner-radius-endmill-only = seule une fraise droite a un rayon de coin

## Parts

job-no-parts = un projet a besoin d'au moins une pièce
job-no-setups = le projet n'a aucun montage ; il en faut au moins un
job-setup-twice = l'id de montage { $id } est utilisé deux fois
job-no-such-setup = pas de montage { $id } dans setups
job-back-of-itself = un montage ne peut pas être son propre verso
job-back-of-a-back = le montage { $id } est lui-même un verso : un verso ne se retourne pas une seconde fois
job-two-backs = le montage { $id } a deux versos : une planche n'a qu'un verso
job-dowels-no-back = les trous de goupille se percent avec le recto d'une planche qui a un verso, et le montage { $id } n'en a pas
job-pieces-spacing = les assemblages doivent être espacés d’au moins deux tailles : au moins deux fois { $size }
job-pieces-shifts = { $count } décalages de joint, mais la grille n’a que { $seams } joints dans ce sens
job-pieces-two-sided = un montage en morceaux ne peut pas encore être double face
job-pieces-copies = un montage en morceaux ne peut pas encore avoir d'instances, et « { $part } » en a
job-pieces-placed = un montage en morceaux ne peut pas encore avoir de pièce placée ailleurs que dessinée, et « { $part } » l'est
job-dowels-not-through = les trous de goupille traversent la planche jusque dans le plateau martyr : réglez « Sous le brut » sur la profondeur des goupilles
job-dowel-not-circle = la forme { $shape } n'est pas un cercle dessiné : un trou de goupille en est un
job-dowel-off-axis = le trou de goupille { $shape } est à { $off } de la ligne autour de laquelle la planche est retournée : sur la planche retournée, il manquerait sa goupille
job-part-twice = la pièce { $id } est listée deux fois
job-part-name-taken = une autre pièce s'appelle « { $name } »
# "parts" is a place in the project file.
job-no-part = aucune pièce { $id } dans parts
job-part-order = les opérations de la pièce { $part } doivent toutes venir avant celles de la pièce { $before }

## Placement and depths

job-scale-range = doit aller de { $low } à { $high }, reçu { $got }
# end_depth is a field of the project file.
job-start-below-end = doit être inférieure à end_depth ({ $end }), reçu { $got }
job-on-line-clearance = un contour sur la ligne n'a pas de côté vers lequel usiner plus ; doit être 0, reçu { $got }

## Surfacing

# Fractions of the tool diameter.
job-surface-stepover = doit aller de { $low } à { $high } du diamètre de l'outil, reçu { $got }
job-surface-too-deep = un surfaçage ne peut pas descendre sous le dessous du brut ({ $thickness } d'épaisseur), reçu { $got }

## Which shapes an operation cuts

job-selector-empty = la sélection a besoin d'un DXF, d'une image, d'un texte, d'un calque ou de formes
job-exclude-no-source = on ne peut exclure des formes que d'un DXF, d'une image ou d'un texte entier
# $source is "dxf", "image" or "text"; $id its number.
job-exclude-missing = la forme { $shape } n'est plus dans { $source ->
    [dxf] le DXF
    [image] l'image
    [group] groupe
   *[text] le texte
} { $id } : choisissez à nouveau les formes à exclure
job-selector-one-source = une sélection désigne un seul DXF, une seule image ou un seul texte, pas plusieurs
# The part in braces is written in the project file as it is; $text is a number.
job-select-letter = la forme { $shape } est une lettre d'un texte et change chaque fois que le texte est refait : sélectionnez plutôt le texte ({"{"}"text": { $text }{"}"})
job-select-traced = la forme { $shape } est vectorisée depuis une image et change chaque fois que l'image est revectorisée : sélectionnez plutôt l'image ({"{"}"image": { $image }{"}"})
job-select-centre-lines = l'image { $image } est vectorisée en lignes médianes ouvertes : usinez-les avec un suivi de tracé, ou vectorisez l'image en contours

## Operations

job-on-line-corners = un contour sur la ligne n'a pas de coins intérieurs à dégager
job-tbone-wall = un T-bone a besoin du mur qu'il longe : le plus long ou le plus court
job-wall-only-tbone = seul un T-bone a un mur à longer
job-corner-chosen-twice = deux choix pour le coin en { $at }
job-starts-not-finite = chaque point de départ a besoin de x et y finis
job-stepover-at-most-1 = doit être au plus 1 (une fraction du diamètre de l'outil), reçu { $got }
job-on-line-finish = un contour sur la ligne n'a pas de paroi à finir ; utilisez intérieur ou extérieur
# Lengths without their unit.
job-skin-above-step-down = doit être au plus la profondeur de passe ({ $step_down }), reçu { $got }
job-skin-above-cut = doit être inférieure à la coupe ({ $cut }, profondeur finale moins profondeur de départ), reçu { $got }
job-skin-above-tabs = doit être inférieure à la hauteur des attaches ({ $height }), reçu { $got }
job-pocket-finish-negative = doit être 0 ou plus, reçu { $got }
job-pocket-finish-zero = ne laisse rien à finir : donnez une surépaisseur aux parois ou au fond
job-pocket-finish-through = une poche débouchante n'a pas de fond à finir : mettez la surépaisseur du fond à 0
job-pocket-finish-rest = une poche de reprise est déjà une reprise légère et ne prend pas de passe de finition

## Lists

# Messages joined: "a; b; c" and "a, b, c".
job-semicolons = { $list } ; { $last }
job-commas = { $list }, { $last }

## Project files that can't be read

# $found is the schema_version in the file, as written there ("missing" when there is none).
job-error-version = La version schema_version { $found } du projet n'est pas prise en charge : cette version de Chipload lit de { $oldest } à { $current }. Mettez à jour Chipload ou vérifiez le fichier.
job-error-too-old = La version schema_version { $found } du projet date d'avant les projets et n'est plus lue. Ouvrez-le avec Chipload 0.3.0 et enregistrez-le, ou importez à nouveau son DXF.
# $reason is why the old file can't be carried forward, in English: it names the file's fields.
job-error-cannot-migrate = Ce projet (schema_version { $from }) ne peut pas être ouvert : { $reason }
# $reason is the operating system's or JSON reader's own words, or one of the job-error texts below.
job-error-unreadable = Impossible de lire le fichier de projet { $path } : { $reason }
# $reason is the JSON reader's own words, or the project's problems joined by semicolons.
job-error-invalid = Fichier de projet non valide { $path } : { $reason }
job-error-not-object = doit contenir un objet JSON
# $error is the operating system's words.
job-error-cannot-write = impossible d'écrire : { $error }
job-error-no-backup = impossible de garder la version précédente en .bak : { $error }
# On the command line, after `set`: $paths are the values set, as paths in the project file.
job-set-would-not-load = le projet ne se chargerait plus après avoir modifié { $paths } : { $reason }
job-set-back-follows-front = { $path } ne peut pas être modifié : { $back } est { $front } retourné et partage son brut et son origine pièce. Modifiez { $instead } à la place.
job-path-moved = { $path } n'existe plus dans un projet : depuis le schéma 41, les placements d'une pièce sont dans ses montages. Utilisez { $instead }.

## The tool library and machine profiles

# $path is the library, settings or recovery file; $found its schema_version as written there.
job-library-error-version = { $path } : schema_version { $found } n'est pas prise en charge : cette version de Chipload lit { $current }. Mettez à jour Chipload ou vérifiez le fichier.
# $reason is the operating system's or JSON reader's own words, or a job- text.
job-library-error-unreadable = Impossible de lire { $path } : { $reason }
# $reason is the JSON reader's own words, or the file's rule violations (in English).
job-library-error-invalid = Fichier non valide { $path } : { $reason }
job-library-error-unwritable = Impossible d'écrire { $path } : { $reason }
# A change the library refuses: $reason is one of the texts below, or the app's own words.
job-library-error-refused = { $reason }
job-library-no-tool = aucun outil nommé « { $name } »
job-library-no-machine = aucune machine nommée « { $name } »
job-library-no-material = aucun matériau nommé « { $name } »
job-library-material-exists = un matériau nommé « { $name } » existe déjà
# $entry is "tool" or "machine".
job-library-no-entry = { $entry ->
    [machine] aucune machine nommée
   *[tool] aucun outil nommé
} « { $name } »
# A file to import that holds the other library: $path is the file, $hint one of the two texts after it.
job-library-other-file = { $path } : { $hint }
job-library-holds-machines = ce fichier contient des profils de machine, pas des outils : importez-le comme machines
job-library-holds-tools = ce fichier contient des outils, pas des profils de machine : importez-le comme outils
# A value that differs between a project and the library, or a library and a file:
# "diameter 6 mm -> 8 mm". $what is job-library-field; $from and $to its values. Values
# that are words of the project file (endmill, vbit, cw, ccw, files, program, mm, inch,
# bottom-left, …) and names are written as they are.
job-library-change = { $what } { $from } -> { $to }
job-library-field = { $field ->
    [type] type
    [diameter] diamètre
    [flutes] dents
    [centre-cutting] coupe au centre
    [rpm] vitesse de broche
    [angle] angle
    [tip] pointe
    [corner-radius] rayon de coin
    [id] numéro
    [cutting-values] valeurs de coupe
    [post] post-processeur
    [G-code-units] unités G-code
    [tool-changes] changements d'outil
    [safe-Z] Z de sécurité
    [spindle] broche
    [max-feed] avance max
    [path-blend] lissage de trajectoire
    [travel] course
    [work-zero] origine pièce
    [max-overcut] prof. max sous le brut
    [tool-values] valeurs d'un outil
    [style-tool] outil
    [style-settings] opération
   *[other] { $field }
}
# An angle in degrees, $degrees without its unit.
job-library-degrees = { $degrees }°
# No value.
job-library-none = aucun
job-library-yes-no = { $value ->
    [yes] oui
    [no] non
   *[unknown] inconnu
}
# The travel of a machine: $x and $y without their unit, $z with it.
job-library-travel = X{ $x } Y{ $y } Z{ $z }
job-library-work-zero-origin = origine du dessin
# $corner is a word of the project file: bottom-left, top-right, …
job-library-work-zero-stock = brut { $corner }
# $x and $y are lengths without their unit.
job-library-work-zero-point = point X{ $x } Y{ $y }
# A tool's cutting values: feeds and the step down with their units, the stepover a fraction.
job-library-cutting = rainure { $slot_feed } / { $slot_step_down }, évidement { $feed } / { $step_down } × { $stepover }, plongée { $plunge }
job-library-values-moved = { $material } : les valeurs de { $tool } sont maintenant ses données de coupe pour { $material }
job-library-values-dropped = { $material } : les valeurs d'un outil absent de la bibliothèque d'outils (uid { $uid }) ont été supprimées
job-library-other-values = autres valeurs
job-shapes-no-entry = cette entrée n'existe pas dans la bibliothèque de formes
job-shapes-bad-name = « { $name } » ne peut pas être un nom : de 1 à { $most } caractères, aucun de / \ : * ? " < > |, sans point ni espace au début
# A library tool put into a project: $id is its number there.
job-library-tool-there = outil { $id } (déjà dans le projet)
job-library-tool-added = outil { $id } (ajouté)
# $taken is the number the tool has in the library, taken in the project by another tool.
job-library-tool-added-as = outil { $id } (ajouté comme { $id } ; l'outil { $taken } était pris)
# How a project's tool or machine stands to the library entry it was copied from. $entry
# is "tool" (a library tool) or "profile" (a machine profile); $name the entry's name.
job-link-none = pas de votre bibliothèque
job-link-missing-named = { $entry ->
    [profile] le profil
   *[tool] l'outil de bibliothèque
} « { $name } » n'est pas dans votre bibliothèque
job-link-missing = { $entry ->
    [profile] son profil
   *[tool] son outil de bibliothèque
} n'est pas dans votre bibliothèque
job-link-same = { $entry ->
    [profile] du profil
   *[tool] de l'outil de bibliothèque
} « { $name } »
# $changes lists what updating would change (job-library-change texts).
job-link-differs = { $entry ->
    [profile] diffère du profil
   *[tool] diffère de l'outil de bibliothèque
} « { $name } » : { $changes }

## Importing a library file

# $list is "tools" or "machines", the list in the file.
job-import-empty = Le fichier ne contient { $list ->
    [machines] aucune machine
   *[tools] aucun outil
}.
# $names are the entries' names, separated by commas.
job-import-added = Ajoutés : { $names }
job-import-new = Nouveaux : { $names }
job-import-same = Déjà dans la bibliothèque : { $names }
# $differences are job-library-change texts joined by semicolons.
job-import-replaced = Remplacé : { $name } (fichier : { $differences })
job-import-kept = Le vôtre gardé : { $name } (fichier : { $differences })
job-import-differs = Diffère du vôtre : { $name } (fichier : { $differences })
job-import-default = Par défaut : { $name }
job-import-becomes-default = Devient celui par défaut : { $name }
job-polygon-sides = un polygone a de { $least } à { $most } côtés, reçu { $got }
job-star-inner = le rayon intérieur d'une étoile est supérieur à 0 et inférieur à son rayon ({ $most }), reçu { $got }
job-ellipse-axis = un axe de l'ellipse doit dépasser { $least }, reçu { $got }

# Styles: operations saved by name (docs/specs/styles.md). $reason is in English.
job-style-unreadable = le style « { $name } » ne peut pas être lu : { $reason }
job-style-exists = un style nommé « { $name } » existe déjà (remplacez-le ou choisissez un autre nom)
job-style-none = aucun style nommé « { $name } »
job-style-no-operation = le projet n'a pas d'opération { $number }
job-style-tool-not-in-library = l'outil { $tool } n'est pas dans votre bibliothèque : enregistrez-le d'abord dans la bibliothèque
# What differs between two styles of the same name: theirs and the other one's.
job-style-these-settings = ces réglages
job-style-other-settings = d'autres réglages
job-instance-twice = deux instances portent le numéro { $id }
job-spline-points = { $closed ->
    [closed] une spline fermée
   *[open] une spline ouverte
} a besoin d'au moins { $least } points, a { $got }
job-spline-closed-direction = une spline fermée n'a pas d'extrémités à orienter
job-spline-direction-range = doit être supérieur à -π et au plus π radians (-180° à 180°), reçu { $got }
job-radii-count = un rayon par point : { $wanted }, reçu { $got }
job-radius-at-end = l'extrémité d'une polyligne ouverte n'a pas de coin à arrondir
job-radius-not-a-corner = ses côtés se raccordent sans angle, ou continuent tout droit ou repartent en arrière : pas de coin à arrondir
job-radius-too-large = est trop grand pour les côtés voisins : au plus { $most }
job-cove-beside-arc = une gorge demande deux côtés droits : un côté de ce coin est un arc (un rayon positif l'arrondit)
job-cove-too-large = est une gorge trop grande pour les côtés voisins : au plus { $most } de profondeur
job-radii-and-corner-radius = donnez soit un rayon pour tous les coins, soit un rayon par coin (le rayon de coin est alors 0)
