# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses, planning notes, the time estimate, chip loads and the
# drawing's facts. A length or feed argument brings its own unit ("12.5 mm",
# "1200 mm/min").

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = le post-processeur { $post } n'écrit que du G-code en mm (sa configuration ne liste pas "{ $units }" sous units)

## Planning notes

pipeline-drawing-outside-stock = Le dessin dépasse du brut
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = Les { $count } instances usinent de X{ $x0 } à { $x1 }, de Y{ $y0 } à { $y1 }, au-delà du brut ({ $stock_x } × { $stock_y }) ; vérifiez le brut ou les instances de la pièce.
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = Pièce { $part } : les { $count } instances usinent de X{ $x0 } à { $x1 }, de Y{ $y0 } à { $y1 }, au-delà du brut ({ $stock_x } × { $stock_y }) ; vérifiez le brut ou les instances de la pièce.
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label } : le calque "{ $layer }" est dans { $sources } ; l'opération les usine tous. Limitez-la à un seul (sélectionnez le calque sous ce DXF dans le Navigateur)
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } et { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = image { $id }
pipeline-source-drawn = formes dessinées

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } s
pipeline-duration-minutes = { $minutes } min { $seconds } s
pipeline-duration-hours = { $hours } h { $minutes } min
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = Temps estimé : { $total } (coupe { $cutting }, rapides { $rapids }, broche { $spindle }){ $changes ->
    [0] {""}
    [one] , plus { $changes } changement d'outil
   *[other] , plus { $changes } changements d'outil
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}Pièce { $number } ({ $name }) : { $time }
pipeline-estimate-part-counted = {"  "}Pièce { $number } ({ $name }) : { $time } ; { $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label } : { $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label } : { $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}Fichier { $number } : { $time }
pipeline-counts = coupe { $cutting }, plongées { $plunging }, rapides { $rapids }, { $lifts ->
    [one] { $lifts } remontée
   *[other] { $lifts } remontées
}
pipeline-estimate-counts = {"  "}En tout : { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label } : { $time } ; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label } : { $time } ; { $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}Aux avances programmées (rapides à { $rate }, supposé : réglez l'avance max de la machine pour une meilleure estimation) ; l'accélération et les coins rallongent le temps réel.
pipeline-estimate-rapids = {"  "}Aux avances programmées (rapides à l'avance max de la machine, { $rate }) ; l'accélération et les coins rallongent le temps réel.

## Chip load

pipeline-chip-load-title = Avance par dent (à l'avance de coupe) :
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label } : { $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = réglez le nombre de dents de l'outil pour voir l'avance par dent
pipeline-chip-load-no-rpm = réglez la vitesse de broche de l'outil pour voir l'avance par dent
pipeline-chip-load-no-tool = aucun outil
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = Avance par dent : l'épaisseur du copeau que prend chaque arête de coupe, avance / (vitesse de broche × dents). Trop fin, l'outil frotte et chauffe ; trop épais, il peut casser. Elle dépend de la matière, de l'outil et de la machine ; à titre indicatif, le bois et les plastiques avec des outils de { $small_tool }–{ $large_tool } prennent souvent { $wood_low }–{ $wood_high }, l'aluminium { $aluminium_low }–{ $aluminium_high }. Vérifiez les valeurs du fabricant de l'outil.

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = Unités : { $units } ({ $from ->
    [dxf] du dxf
    [svg] du svg
   *[user] choix de l'utilisateur
})
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = Étendue : X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = Importé : { $items }
pipeline-report-flattened = Aplati : { $items }
pipeline-report-ignored = Ignoré : { $items }
pipeline-report-no-issues = Problèmes : aucun
pipeline-report-issues = Problèmes ({ $count }) :
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] avertissement
   *[error] erreur
}] { $issue }
pipeline-report-issue-on = { $issue } (contour { $contour })
pipeline-report-contours = Contours ({ $count }) :
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } calque { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] ouvert
    [invalid] INVALIDE
    [hole] trou
   *[outer] extérieur
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = ligne { $line } : { $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = fichier { $file } : { $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = fichier { $file }, ligne { $line } : { $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = La vérification du G-code a échoué :
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = Le dessin (X{ $x0 } à { $x1 }, Y{ $y0 } à { $y1 }) dépasse du brut ({ $width } × { $length }) ; vérifiez le brut du montage.

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = le projet a { $count } DXF ({ $dxfs }) : indiquez lequel placer
pipeline-no-dxf = il n'y a pas de DXF { $id }
pipeline-place-nothing-imported = le projet n'a pas de dessin importé à déplacer
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = le dessin importé
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = impossible de déplacer le dessin de ({ $dx }, { $dy })
pipeline-place-already-there = Le dessin est déjà à cet endroit ; rien n'a été déplacé.
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = { $what } tourné de { $degrees }° { $direction ->
    [ccw] dans le sens anti-horaire
   *[cw] dans le sens horaire
}
pipeline-place-reset = { $what } remis là où le DXF le place
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = { $what } mis à l'échelle ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled } (maintenant { $width } × { $height })
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = { $what } déplacé de X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done } ; il est maintenant { $placement }.
pipeline-place-moved-starts = { $count ->
    [one] { $count } point de départ déplacé avec lui.
   *[other] { $count } points de départ déplacés avec lui.
}
pipeline-place-moved-corners = { $count ->
    [one] { $count } choix de coin déplacé avec lui.
   *[other] { $count } choix de coin déplacés avec lui.
}
pipeline-place-moved-tabs = { $count ->
    [one] { $count } attache placée à la main déplacée avec lui.
   *[other] { $count } attaches placées à la main déplacées avec lui.
}
pipeline-place-drawn-stay = Les formes dessinées dans Chipload restent où elles sont.
pipeline-place-other-dxfs-stay = Les autres DXF restent où ils sont.
pipeline-place-work-zero-stays = L'origine pièce reste au point X{ $x }, Y{ $y } ; vérifiez qu'elle est toujours là où vous la voulez.
pipeline-place-margin = la marge doit être 0 ou plus, reçu { $got }
pipeline-place-stock-follows = le brut est centré sur le dessin et le suit, aligner le dessin dessus ne change donc rien : choisissez d'abord une position du brut à l'origine du dessin
pipeline-cut-outline = Contour de la coupe : { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, outil compris) : le plus petit brut qui contient le travail.
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = la rotation doit être un nombre de degrés, reçu { $got }
pipeline-place-scale = l'échelle doit être un nombre supérieur à 0, reçu { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = cela mettrait le dessin à l'échelle ×{ $factor } par rapport au DXF ; elle doit rester entre ×{ $min } et ×{ $max }
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = la { $what ->
    [height] hauteur
   *[width] largeur
} doit être supérieure à 0, reçu { $got }
pipeline-place-no-size = le dessin importé n'a pas de { $what ->
    [height] hauteur
   *[width] largeur
} à mettre à l'échelle
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = comme dans le DXF
pipeline-placement-from-dxf = { $parts } par rapport au DXF
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = mis à l'échelle ×{ $factor }
pipeline-placement-turned = tourné de { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = déplacé de X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count ->
    [one] { $count } forme issue de splines ou d'ellipses a été approchée
   *[other] { $count } formes issues de splines ou d'ellipses ont été approchées
} à { $within } près à la taille d'avant ; mises à l'échelle ×{ $factor }, elles peuvent s'écarter de leurs courbes jusqu'à { $off }. Mettez à jour depuis le DXF pour les approcher à nouveau à cette taille.
pipeline-scale-contours = { $was ->
    [one] { $was } contour fermé
   *[other] { $was } contours fermés
} avant, { $now } maintenant : les écarts sont joints à { $within } près à la nouvelle taille. Vérifiez le rapport d'import et les sélections des opérations.
# --units is an option of the command line.
pipeline-scale-units = Si les unités du DXF sont fausses, définissez-les plutôt lors de la mise à jour (--units), pour que le projet les enregistre.

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = { $file } ajouté comme { $kind } { $id } "{ $name }" : { $count } { $count ->
    [one] forme
   *[other] formes
}.
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count ->
    [one] L'opération { $operations } continue d'usiner { $name } seulement : le nouveau DXF a aussi ses calques.
   *[other] Les opérations { $operations } continuent d'usiner { $name } seulement : le nouveau DXF a aussi leurs calques.
}
pipeline-dxf-removed = { $kind } { $id } "{ $name }" retiré avec { $count ->
    [one] sa forme
   *[other] ses { $count } formes
}.
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label } : les formes { $shapes } n'existent plus ; choisissez à nouveau sa géométrie
pipeline-dxf-gone = { $label } : son DXF n'existe plus ; choisissez à nouveau sa géométrie
pipeline-dxf-updated = Mis à jour depuis { $file } : { $unchanged } inchangé(s), { $changed } modifié(s), { $added } ajouté(s), { $removed } supprimé(s).
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = Placé comme avant : { $placement }.
pipeline-dxf-geometry-changed = { $label } : géométrie modifiée (formes { $shapes }) ; vérifiez son parcours d'outil
pipeline-dxf-layer-updated = { $label } : le calque { $layer } utilise maintenant le dessin mis à jour ; vérifiez son parcours d'outil

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = Opération { $number } : { $count ->
    [one] sa forme exclue retrouvée.
   *[other] ses { $count } formes exclues retrouvées.
}
pipeline-left-out-lost = Opération { $number } : { $count ->
    [one] { $count } forme exclue non retrouvée
   *[other] { $count } formes exclues non retrouvées
} : choisissez à nouveau les formes à exclure.
pipeline-no-image = il n'y a pas d'image { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = écriture de l'image : { $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images : impossible de lire l'image de l'image { $id } : { $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = { $file } vectorisé ({ $width } × { $height }, seuil { $threshold }{ $picked ->
    [yes] , choisi
   *[no] {""}
}) : { $count } { $lines ->
    [yes] { $count ->
        [one] ligne médiane
       *[other] lignes médianes
    }
   *[no] { $count ->
        [one] forme
       *[other] formes
    }
} sur le calque { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }) : non vectorisée, un fond sur lequel dessiner
pipeline-image-nothing-black = Rien n'est noir : changez le seuil, ou inversez si l'image est claire sur fond sombre.
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = Traits de { $narrow } à { $wide } de large : usinez-les avec un suivi de tracé.
pipeline-image-closed-lines = { $count ->
    [one] { $count } ligne fermée : une opération Contour ou une poche peut l'usiner, comme tout autre contour.
   *[other] { $count } lignes fermées : une opération Contour ou une poche peut les usiner, comme tout autre contour.
}
pipeline-image-dots = { $count ->
    [one] { $count } point trop petit pour une ligne médiane exclu.
   *[other] { $count } points trop petits pour une ligne médiane exclus.
}
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count ->
    [one] { $count } tache plus petite que { $area } mm² supprimée.
   *[other] { $count } taches plus petites que { $area } mm² supprimées.
}
pipeline-image-black-at-border = Le noir touche le bord de l'image et est fermé le long de celui-ci ; si c'est le fond, inversez.
pipeline-image-without-arcs = { $count ->
    [one] { $count } forme gardée en lignes : ses arcs passaient trop près d'une autre forme.
   *[other] { $count } formes gardées en lignes : leurs arcs passaient trop près d'une autre forme.
}
pipeline-image-unsimplified = { $count ->
    [one] { $count } forme gardée telle que vectorisée : le lissage la faisait se croiser.
   *[other] { $count } formes gardées telles que vectorisées : le lissage les faisait se croiser.
}
pipeline-no-text = il n'y a pas de texte { $id }
pipeline-no-group = il n'y a pas de groupe { $id }
pipeline-group-imported = la forme { $shape } appartient à un DXF ou une image, qui garde ses formes ensemble : seuls les formes dessinées et les textes se groupent
pipeline-group-no-name = un groupe a besoin d'un nom
pipeline-ungroup-cut-texts = l'opération { $op } usine le groupe « { $name } », qui a des textes : choisissez d'abord à nouveau ses formes, ou sortez les textes du groupe
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text } : impossible de fusionner les contours des lettres qui se chevauchent : { $error }
pipeline-text-arc-long = la ligne { $line } de { $text } est plus longue que son cercle ({ $round } de tour) : agrandissez le rayon, ou réduisez le texte
pipeline-text-arc-centre = la ligne { $line } de { $text } atteindrait le centre de son cercle : agrandissez le rayon
pipeline-text-along-long = la ligne { $line } de { $text } mesure { $length }, plus que la forme qu'elle suit ({ $shape } à cet endroit) : réduisez le texte, ou déplacez-le le long de la forme
pipeline-text-along-offset = la ligne { $line } de { $text } est à { $offset } de la forme qu'elle suit, ce qui ne laisse aucune ligne là où la forme se courbe davantage : réduisez le décalage ou l'interligne
pipeline-text-along-tight = La ligne { $line } de { $text } passe dans une courbe plus serrée que la hauteur de ses lettres (rayon { $radius }) : ses lettres s'y resserrent et peuvent se chevaucher.
pipeline-text-along-stays = { $text } garde ses lettres où elles sont ; il ne peut pas suivre sa forme : { $why }
pipeline-text-along-let-go = { $text } ne suit plus la forme { $shape }, qui n'existe plus : il est écrit droit là où il était.
pipeline-shape-followed = des textes suivent la forme { $id } ({ $texts }) : ajoutez --straighten-texts pour les écrire droits là où ils sont, puis la supprimer
pipeline-text-font-missing = La police « { $font } » n'est pas sur cet ordinateur. { $text } garde ses lettres et est usiné tel quel ; pour changer ses mots ou sa taille, choisissez une autre police.
pipeline-text-no-font = Il n'y a pas de police « { $font } » sur cet ordinateur. Intégrées : { $fonts } ; `chipload text fonts` liste aussi celles de l'ordinateur.
pipeline-text-moved = { $text } déplacé : { $count } { $count ->
    [one] lettre
   *[other] lettres
} telles quelles (sa police n'est pas sur cet ordinateur)
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = { $text } écrit en { $font }, { $height } de haut ({ $width } × { $tall }) : { $count } { $count ->
    [one] forme
   *[other] formes
} sur le calque { $layer }.
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } n'a pas de lettre pour "{ $missing }" : exclue.
pipeline-text-missing-arabic = { $font } n'a pas de lettres arabes : « { $missing } » omis. Choisissez Noto Naskh Arabic ou Noto Kufi Arabic.
pipeline-text-dropped = { $count ->
    [one] { $count } contour trop petit pour être usiné exclu.
   *[other] { $count } contours trop petits pour être usinés exclus.
}

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = le projet n'a pas d'outil { $tool } ; copiez-en un depuis votre bibliothèque avec `tool use`
pipeline-no-tool = le projet n'a pas d'outil { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = il n'y a pas d'opération { $number } ; le projet en a { $count }
pipeline-name-copy = { $name } (copie)
pipeline-op-move-same = l'opération { $number } y est déjà
pipeline-op-board-surface = le surfaçage de toute la planche appartient au montage et y reste en premier
pipeline-tab-no-ring = l'opération { $number } n'a pas de contour à moins d'un diamètre d'outil de { $at } ; `chipload op tabs` liste ses attaches
pipeline-tab-none-there = l'opération { $number } n'a pas d'attache à moins d'un diamètre d'outil de { $at } ; `chipload op tabs` liste ses attaches
pipeline-tab-no-tabs = l'opération { $number } n'a pas d'attaches : seul un contour avec attaches en a à placer
pipeline-corner-none-there = l'opération { $number } n'a pas de coin en { $at } ; `chipload op corners` liste ses coins
pipeline-corner-not-profile-or-pocket = l'opération { $number } n'a pas de coins à choisir : seuls les contours et les poches ont des dogbones
pipeline-no-setup = pas de montage { $id } dans le projet
pipeline-setup-name-empty = un montage a besoin d'un nom
pipeline-last-setup = un projet a besoin d'au moins un montage
pipeline-setup-not-a-back = le montage { $id } n'est le verso d'aucun autre : indiquez d'abord --back-of
pipeline-back-text = { $label } grave le texte { $text } au verso : il se lit à l'endroit depuis le recto, où il est dessiné, donc au verso il se lit en miroir. Pour qu'il s'y lise à l'endroit, décomposez-le (text explode) et mettez ses formes en miroir (shape mirror)
pipeline-mirrored-text = La pièce { $part } est en miroir : son texte { $text } se lit à l'envers sur le panneau, et à l'endroit quand la pièce est retournée face contre le support
pipeline-surface-over-pins = { $label } surface le verso au-dessus des goupilles, sur { $depth } : enfoncez les goupilles d’au moins { $depth } sous la face du verso, sinon la fraise les touche
pipeline-dowels-there = le recto a déjà des trous de goupille : opération { $number }
pipeline-dowels-none = le recto n'a pas de trous de goupille à retirer
pipeline-dowels-not-two = l'opération des trous de goupille perce { $count } cercles, et les replacer demande ses deux : retirez-les et ajoutez-les à nouveau
pipeline-dowels-missing = { $back } est remis en place par des goupilles, et { $front } n'a pas de trous de goupille pour elles : ajoutez-les, ou calez la planche dans un coin de butée
pipeline-dowels-no-shapes = il n'y a pas de forme sur la planche au-delà de laquelle placer les trous de goupille
pipeline-dowels-tight = seulement { $room } entre les coupes et le bord du brut sur l'axe de retournement, et un trou de goupille demande { $needed } : les trous sont faits là quand même ; déplacez-les, ou agrandissez le brut ou réduisez les goupilles, si cela ne convient pas
pipeline-dowels-broken = entame un trou de goupille après qu'il est fait, la goupille ne tiendra pas ferme : déplacez le trou sur l'axe de retournement, loin des usinages
pipeline-name-dowels = Trous de goupille
pipeline-setup-has-parts = le montage { $name } a { $count } pièce(s) ; déplacez-les d'abord vers un autre montage, ou retirez-les avec lui
pipeline-no-setup-cut = aucun montage n'est actif avec quelque chose à usiner
pipeline-not-a-pocket = l'opération { $number } n'est pas une poche ; seules les poches font de la reprise des restes
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = opération { $number } : { $reason }
pipeline-rest-dogbones = elle a des dogbones, et les dogbones et la reprise des restes ne peuvent pas encore être combinés ; les coins en dogbone n'ont pas besoin de reprise
pipeline-rest-not-endmill = l'outil { $tool } n'est pas une fraise
pipeline-not-a-vcarve = l'opération { $number } n'est pas une gravure en V ; seules les gravures en V ont une passe de fond
pipeline-not-a-relief = l'opération { $number } n'est pas un relief ; seuls les reliefs ont une passe d'ébauche
pipeline-floor-not-endmill = l'outil { $tool } n'est pas une fraise ; une passe de fond usine avec une fraise
pipeline-rest-before-not-endmill = l'outil { $tool } qui la précède n'est pas une fraise
pipeline-rest-not-smaller = l'outil { $tool } ({ $diameter }) n'est pas plus petit que l'outil { $before } ({ $before_diameter }) qui le précède
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = le projet a { $count } DXF ({ $dxfs }) : indiquez lequel mettre à jour
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = le projet n'a pas de fraise : un surfaçage en demande une (copiez-en une avec `tool use`)
pipeline-setup-no-parts = Le montage n'a pas de pièce où mettre le surfaçage : ajoutez-y d'abord une pièce
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = l'outil { $tool } est de type { $type } ; un surfaçage demande une fraise

## Errors: drawn shapes

pipeline-shape-not-drawable = seuls les cercles, rectangles et polylignes peuvent être dessinés
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = la forme { $id } est de type { $kind } ; son type ne peut pas changer
pipeline-no-shapes-given = aucune forme indiquée
pipeline-shape-twice = la forme { $id } est indiquée deux fois
pipeline-no-shape = il n'y a pas de forme { $id }
pipeline-shape-imported-copy = la forme { $id } a été importée du DXF ; seules les formes dessinées peuvent être copiées ou mises en miroir
pipeline-shapes-no-extent = les formes n'ont aucune étendue
pipeline-shapes-no-item = la bibliothèque de formes n'a pas « { $name } »
pipeline-shapes-file-empty = « { $name } » ne contient aucune forme
pipeline-shapes-nothing-to-save = sélectionnez des formes ou des textes à enregistrer
pipeline-shapes-exists = la bibliothèque de formes a déjà « { $name } »
pipeline-shapes-flat = les formes n'ont ni largeur ni hauteur pour la mise à l'échelle
pipeline-shapes-group-exists = la bibliothèque de formes a déjà un groupe « { $name } »
pipeline-shapes-no-group = la bibliothèque de formes n'a pas de groupe « { $name } »
pipeline-shapes-group-not-empty = le groupe « { $name } » n'est pas vide : déplacez ou supprimez d'abord son contenu
pipeline-shapes-file-error = { $path } : { $error }
pipeline-shape-imported-transform = la forme { $id } n'est pas une forme dessinée : seules les formes dessinées peuvent être déplacées, tournées ou mises à l'échelle (décomposez d'abord son DXF)
pipeline-reference-points = les deux points sont trop proches pour mesurer une longueur entre eux
pipeline-reference-length = la nouvelle longueur doit être supérieure à 0, reçu { $got }
pipeline-stretch-size = la taille doit être supérieure à 0, reçu { $got }
pipeline-stretch-flat = les formes n'ont pas d'étendue dans ce sens à étirer
pipeline-construction-imported = la forme { $id } n'est pas une forme dessinée : seules les formes dessinées peuvent être de la géométrie de construction (décomposez d'abord son DXF)
pipeline-construction-used = { $label } désigne de la géométrie de construction, qui n'est jamais usinée : elle ne peut pas s'exécuter tant qu'elle n'usine pas d'autres formes.
pipeline-transform-not-numbers = le déplacement, la rotation et le centre doivent être des nombres
pipeline-shapes-copy-imported = seules les formes dessinées peuvent être copiées, pas les formes importées
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = la forme { $id } a été importée du DXF et ne peut pas être modifiée ici ; modifiez le dessin et utilisez Mettre à jour le dessin depuis un DXF

## Errors: parts and instances

pipeline-no-part = Aucune pièce { $id } dans le projet
# $id is an instance's number in the part (2 on).
pipeline-no-instance = La pièce « { $part } » n'a pas d'instance { $id }
pipeline-part-name-empty = Le nom d'une pièce ne peut pas être vide
pipeline-part-name-taken = Une autre pièce s'appelle « { $name } »
pipeline-last-part = Un projet a besoin d'au moins une pièce : c'est la dernière
pipeline-part-has-operations = La pièce { $name } a { $count ->
    [one] { $count } opération : déplacez-la d'abord vers une autre pièce, ou retirez-la avec elle
   *[other] { $count } opérations : déplacez-les d'abord vers une autre pièce, ou retirez-les avec elle
}
pipeline-part-no-operation = Aucune opération { $number } dans le projet
pipeline-part-cuts-nothing = La pièce n'usine rien
pipeline-copies-gap = L'écart doit être 0 ou plus, reçu { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = la taille de cellule doit être entre { $min } et { $max }, reçu { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = une cellule de { $cell } donne { $cells } cellules pour ce brut, plus de { $most } ; utilisez une cellule plus grande
pipeline-simulate-stock-too-large = le brut est trop grand pour être simulé avec des cellules de { $cell } (plus de { $most } cellules)
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG : { $error }

## Post-processors

pipeline-post-no-settings = pas de dossier des réglages, donc pas de post-processeur "{ $name }"
pipeline-post-no-folder = Pas de post-processeur "{ $name }" : il n'est pas intégré, et il n'y a pas de dossier posts
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = pas de dossier posts
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = Nom : { $name }
pipeline-post-controllers = Pour : { $controllers }
pipeline-post-builtin = Intégré
pipeline-post-yours = Le vôtre
pipeline-post-settings = Réglages : { $path }
pipeline-post-template = Modèle : { $path }
pipeline-post-extension = Extension de fichier : { $extension }
pipeline-post-decimals = Décimales : { $mm } (mm), { $inch } (inch)
pipeline-post-units-list = Unités G-code : { $units }
pipeline-post-arcs = Arcs : { $arcs ->
    [arcs] G2/G3
   *[lines] en petites lignes (G1)
}
pipeline-post-tool-changes = Plusieurs outils : { $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = Temporisation de la broche : { $seconds } s
pipeline-post-no-dwell = Temporisation de la broche : aucune

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error } (valeurs intégrées par défaut utilisées)
pipeline-library-no-profile = aucun profil de machine nommé « { $name } »
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = machine : { $name } ({ $how ->
    [default] profil par défaut
   *[profile] profil
})
pipeline-library-tool = outil { $tool } : { $name } (outil par défaut)
pipeline-library-material = matériau : { $name } (matériau par défaut)
pipeline-library-thickness = épaisseur du brut : { $thickness } (par défaut)
pipeline-library-no-tool = aucun outil nommé « { $name } » dans votre bibliothèque d'outils
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = outil { $tool } : { $name }
pipeline-start-no-tools = aucun outil : ajoutez-en un sous Outils avant de générer
pipeline-start-material = matériau : { $name }
pipeline-start-thickness = épaisseur du brut : { $thickness }
pipeline-start-board-fit = planche : ajustée autour du dessin, marge { $margin }
pipeline-start-board-size = planche : { $x } × { $y }, centrée sur le dessin
# $where is "top" or "bottom".
pipeline-start-z-zero = zéro Z : { $where ->
    [bottom] le martyr (le dessous de la planche)
   *[top] le dessus de la planche
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = post-processeur « { $name } » : { $error }
pipeline-library-unknown-post = Machine « { $name } » : ce Chipload n'a pas de post-processeur « { $post } » ; les projets qui l'utilisent ne peuvent pas produire de G-code tant qu'il ne l'a pas
pipeline-material-chosen = Matériau : { $name }
pipeline-material-none = Matériau { $name } plus choisi ; les avances restent telles quelles
pipeline-material-op-set = Opération { $op } ({ $name }) : avances de { $material }
pipeline-material-tool-speed = L'outil { $tool } tourne à { $rpm } rpm, comme le veut { $material }
pipeline-material-op-kept = Opération { $op } ({ $name }) : l'outil { $tool } n'a pas de valeurs pour { $material } ; ses avances ne changent pas
pipeline-material-tool-not-in-library = L'outil { $tool } n'est pas dans votre bibliothèque d'outils : enregistrez-le d'abord (tool save), ensuite ses valeurs pourront aller dans un matériau

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = Impossible d'écrire la copie de récupération { $path } : { $reason }
pipeline-recovery-locked = déjà verrouillée

## Dragging a picture's or text's box

pipeline-box-turn-centre = la poignée de rotation est sur le centre
pipeline-box-no-size = la boîte n'a pas de taille
# $min is the smallest size, a length.
pipeline-box-too-small = elle ne peut pas être plus petite que { $min }
pipeline-box-no-corner = une boîte n'a pas de coin { $corner }

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name } (outil { $tool }, opérations { $operations })

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = { $kind } { $id } « { $name } » décomposé en { $count } { $count ->
    [one] forme dessinée
   *[other] formes dessinées
}. Le projet ne connaît plus le fichier { $kind }.
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = { $count ->
    [one] La forme { $shapes } était en morceaux qui ne se rejoignent pas : chaque morceau est maintenant une forme.
   *[other] Les formes { $shapes } étaient en morceaux qui ne se rejoignent pas : chaque morceau est maintenant une forme.
}
pipeline-explode-circle-start = { $count ->
    [one] Le cercle { $shapes } commence maintenant à son point de droite, dans le sens antihoraire, comme les cercles dessinés : sa coupe peut commencer ailleurs sur lui.
   *[other] Les cercles { $shapes } commencent maintenant à leur point de droite, dans le sens antihoraire, comme les cercles dessinés : leurs coupes peuvent commencer ailleurs sur eux.
}
pipeline-explode-dropped = { $count ->
    [one] La forme { $shapes } n'avait que des segments plus courts que { $tolerance } et a disparu.
   *[other] Les formes { $shapes } n'avaient que des segments plus courts que { $tolerance } et ont disparu.
}
pipeline-explode-twins = { $count ->
    [one] La forme { $shapes } était dessinée deux fois, superposée à une autre sur son calque, et a disparu.
   *[other] Les formes { $shapes } étaient dessinées deux fois, superposées à d'autres sur leurs calques, et ont disparu.
}
# $label is an operation's label.
pipeline-explode-selects = { $label } sélectionne maintenant les formes { $shapes }.
pipeline-explode-no-dxf = le projet n'a aucun DXF à décomposer
pipeline-explode-which-dxf = le projet a { $count } DXF ({ $dxfs }) : indiquez lequel décomposer
pipeline-image-exploded = Image { $id } « { $name } » décomposée en { $count } { $count ->
    [one] forme dessinée
   *[other] formes dessinées
}. L'image n'est plus dans le projet : elle ne peut plus être vectorisée.
pipeline-text-exploded = Texte { $id } { $name } décomposé en { $count } { $count ->
    [one] forme dessinée
   *[other] formes dessinées
}. Ses mots ne peuvent plus être modifiés.
pipeline-explode-no-image = le projet n'a aucune image à décomposer
pipeline-explode-background = l'image { $id } est un fond, non vectorisée : elle n'a aucune forme à décomposer
pipeline-explode-which-image = le projet a { $count } images ({ $images }) : indiquez laquelle décomposer
pipeline-explode-no-text = le projet n'a aucun texte à décomposer
pipeline-explode-which-text = le projet a { $count } textes ({ $texts }) : indiquez lequel décomposer
pipeline-join-gap-range = L'écart doit être de { $least } à { $most }, reçu { $got }.
pipeline-join-imported = La forme S{ $id } vient d'un DXF : décomposez d'abord le DXF.
pipeline-join-none = Aucune extrémité jointe (écart { $gap }).
pipeline-joined = { $pieces } formes jointes en { $count }, dont { $closed } fermées ; plus grand écart fermé { $widest }.
pipeline-joined-touching = { $pieces } formes jointes en { $count }, dont { $closed } fermées ; leurs extrémités se touchaient.
pipeline-join-open = { $count } { $count ->
    [one] extrémité reste ouverte
   *[other] extrémités restent ouvertes
}.
# $at a point, $nearest a length.
pipeline-join-open-end = L'extrémité en { $at } : l'autre extrémité la plus proche est à { $nearest }.
pipeline-join-open-alone = L'extrémité en { $at } : aucune autre extrémité sur son calque.
pipeline-join-branch = Trois extrémités ou plus se rejoignent en { $at } : pas de jonction à cet endroit.
pipeline-join-converted = { $count ->
    [one] La spline { $ids } est entrée sous forme des lignes et arcs avec lesquels elle est coupée.
   *[other] Les splines { $ids } sont entrées sous forme des lignes et arcs avec lesquels elles sont coupées.
}
pipeline-join-curve-moved = La courbe s'est déplacée de { $moved } au plus près des jonctions : une seule spline par les mêmes points est lisse là où elles se rejoignaient. Ctrl+Z l'annule.
pipeline-edit-imported = S{ $id } vient d'un DXF, d'une image ou d'un texte : éclatez le DXF, ou dessinez la forme, pour la modifier
pipeline-offset-distance = le décalage doit être supérieur à 0, reçu { $got }
pipeline-offset-vanishes = il ne reste rien de S{ $id } à { $distance } à l'intérieur
pipeline-offset-side = S{ $id } est { $closed ->
    [closed] fermée : décalez-la à l'extérieur ou à l'intérieur
   *[open] ouverte : décalez-la à gauche ou à droite
}
pipeline-offset-failed = S{ $id } n'a pas pu être décalée : { $why }
pipeline-new-shapes-cut = { $count ->
    [one] La nouvelle forme est
   *[other] Les { $count } nouvelles formes sont
} sur le calque { $layer }, que { $ops ->
    [one] l'opération { $operations } usine
   *[other] les opérations { $operations } usinent
}.
pipeline-corner-none = S{ $id } n'a pas de coins à arrondir ou chanfreiner
pipeline-corner-not = le coin { $corner } de S{ $id } n'est pas entre deux côtés droits
pipeline-corner-straight = S{ $id } continue tout droit en { $corner } : il n'y a pas de coin
pipeline-corner-too-large = c'est trop grand pour les côtés de S{ $id } : au plus { $most }
pipeline-cove-too-large = cette gorge est trop grande pour les côtés de S{ $id } : au plus { $most } de profondeur
pipeline-cove-beside-arc = le coin { $corner } de S{ $id } est à côté d'un arc : une gorge demande deux côtés droits
pipeline-corner-size = le rayon ou la distance doit être supérieur à 0
pipeline-between-same = choisissez deux formes différentes à relier
pipeline-between-kind = S{ $id } n'est pas une polyligne, une ligne ou un arc dessiné ouvert : seuls ceux-ci se relient à une autre forme par un congé ou un chanfrein
pipeline-between-cove = une gorge (un rayon négatif) se fait à un coin d'une forme : entre deux formes, donnez un rayon de 0 ou plus
pipeline-between-none = aucun congé de { $radius } ne tient entre S{ $a } et S{ $b } sur les parties gardées
pipeline-between-too-large = aucun congé de { $radius } ne tient entre S{ $a } et S{ $b } sur les parties gardées : au plus { $most }
pipeline-between-chamfer-large = un chanfrein de { $distance } demande plus de S{ $a } ou de S{ $b } que les parties gardées n'en ont
pipeline-between-parallel = S{ $a } et S{ $b } sont parallèles à cet endroit : il n'y a pas de coin entre elles
pipeline-between-middle = le congé demanderait un côté du milieu de S{ $id } plus long ; seul un côté d'extrémité est prolongé
pipeline-between-turn = l'arc de S{ $id } devrait grandir d'un tour entier
pipeline-between-chamfer-arc = un chanfrein entre formes relie deux lignes, et le côté choisi sur S{ $id } est un arc
pipeline-between-keep = donnez --keep deux fois : un point près de la partie de chaque forme à garder
pipeline-trim-nothing-crosses = rien ne croise S{ $id } à cet endroit (une forme fermée demande deux croisements) : supprimez-la plutôt
pipeline-trim-everything = ajuster S{ $id } à cet endroit n'en laisserait rien : supprimez-la plutôt
pipeline-extend-not-straight = seule une extrémité droite de S{ $id } peut être prolongée
pipeline-extend-nothing-ahead = rien ne se trouve devant cette extrémité de S{ $id }
pipeline-extend-closed = S{ $id } est fermée : elle n'a pas d'extrémité à prolonger
pipeline-break-at-end = c'est une extrémité de S{ $id } : il n'y a rien à couper
pipeline-segment-not-polyline = S{ $id } n'est pas une polyligne : convertissez-la d'abord (clic droit, Convertir en polyligne)
pipeline-segment-none = S{ $id } a { $count } segments, pas de segment { $segment }
pipeline-segment-only = S{ $id } n'a qu'un segment : supprimez plutôt la forme
pipeline-segment-new-piece = S{ $new } est le nouveau morceau de S{ $id } : ajoutez-le aux opérations qui nomment S{ $id } pour qu'il soit usiné aussi
pipeline-combine-two = il faut au moins deux formes pour les combiner
pipeline-combine-open = S{ $id } est ouverte : seules les formes fermées peuvent être combinées
pipeline-combine-empty = { $op ->
    [subtract] il ne reste rien de S{ $id } : les autres formes la couvrent entièrement
   *[other] les formes n'ont aucune partie en commun : il ne reste rien
}
pipeline-combine-failed = les formes n'ont pas pu être combinées : { $why }
pipeline-array-count = un réseau compte de 2 à { $most } formes avec l'original, reçu { $got }
pipeline-array-spacing = les copies seraient les unes sur les autres : donnez un espacement différent de 0 là où il y a plus d'une colonne ou d'une rangée
pipeline-array-angle = l'angle doit être supérieur à 0 et d'au plus 360 degrés, reçu { $got }
pipeline-align-two = il faut au moins deux formes pour aligner, ou le brut comme repère
pipeline-distribute-three = il faut au moins trois formes pour répartir
pipeline-shape-gone = S{ $id } n'existe plus : { $ops ->
    [one] l'opération { $operations } l'utilisait ; choisissez de nouveau sa géométrie
   *[other] les opérations { $operations } l'utilisaient ; choisissez de nouveau leur géométrie
}.

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = il n'y a rien à exporter : aucune forme n'est affichée là
pipeline-export-no-layer = le dessin n'a pas de calque { $layer }
pipeline-export-unverified = le DXF n'a pas été écrit : S{ $id } ne s'est pas relue à l'identique ({ $why })
pipeline-export-summary = { $count ->
    [one] 1 entité
   *[other] { $count } entités
} sur { $layers ->
    [one] 1 calque
   *[other] { $layers } calques
}, en { $units ->
    [inch] pouces
   *[mm] mm
}.
pipeline-export-renamed = Le calque { $from } s'appelle { $to } dans le DXF : un nom de calque DXF ne peut pas contenir certains de ses caractères.

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = un cadre a au plus { $most } bordures, reçu { $got }
pipeline-frame-gap = l'écart entre les bordures doit être supérieur à 0, reçu { $got }
pipeline-frame-margin = la marge doit être de 0 ou plus, reçu { $got }
pipeline-frame-nothing = il n'y a rien à encadrer : aucune de ces formes n'est dans le dessin
pipeline-frame-size = la largeur et la hauteur d'un cadre doivent être supérieures à 0
pipeline-frame-r = la taille des coins de ce cadre est au plus { $largest }
pipeline-frame-no-fit = aucun cadre de ce type ne tient autour de ces formes
pipeline-frame-borders-fit = { $count ->
    [one] une bordure à { $gap } à l'intérieur ne tient pas dans ce cadre
   *[other] { $count } bordures espacées de { $gap } ne tiennent pas dans ce cadre
}
pipeline-frame-border-width = la largeur de rainure d'une bordure doit être 0 ou plus, reçu { $got }
pipeline-frame-double-width = une bordure double a besoin de sa largeur de rainure : ses deux lignes sont deux fois plus écartées
pipeline-frame-border-corners = seules les bordures d'un cadre rectangulaire peuvent avoir leurs propres coins
pipeline-frame-edited = Le cadre S{ $id } a été modifié à la main : il ne suit plus ce qu'il entoure.
pipeline-frame-lost = Le cadre S{ $id } a perdu sa forme S{ $shape } : il ne suit plus ce qu'il entoure.
pipeline-frame-follows-nothing = Ce qu'entourait le cadre S{ $id } a disparu ; il reste en place et ne suit plus rien.
pipeline-frame-follows-not = Le cadre S{ $id } ne peut pas être redessiné autour de ce qu'il entoure ({ $why }) ; il reste tel quel et ne suit plus rien.
pipeline-frame-not-live = la forme { $id } ne fait pas partie d'un cadre qui suit ce qu'il entoure
pipeline-frame-size-follows = le cadre S{ $id } tient sa taille de ce qu'il entoure : changez plutôt sa marge
pipeline-library-converted = Votre bibliothèque a été mise à jour : les valeurs des matériaux sont maintenant dans les données de coupe des outils (les anciens fichiers sont gardés en .bak).

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = Contour { $number }
pipeline-name-pocket = Poche { $number }
pipeline-name-vcarve = Gravure en V { $number }
pipeline-name-path = Suivi de tracé { $number }
pipeline-name-chamfer = Chanfrein { $number }
pipeline-name-flute = Cannelure { $number }
pipeline-name-pattern = Motif { $number }
pipeline-name-prism = Prisme { $number }
pipeline-name-moulding = Moulure { $number }
pipeline-name-holes = Perçages { $number }
pipeline-name-surface = Surfaçage { $number }
pipeline-name-relief = Relief { $number }
pipeline-name-inlay-pocket = Poche de marqueterie
pipeline-name-inlay-plug = Bouchon de marqueterie
pipeline-name-sign-letters = Lettres
pipeline-name-sign-carving = Sculpture
pipeline-name-sign-background = Fond
pipeline-name-sign-borders = Bordures
pipeline-name-sign-edge = Chanfrein du bord
pipeline-name-sign-cut-out = Découpe
pipeline-name-sign = Enseigne
pipeline-sign-raised-imported = une enseigne en relief autour des formes d'une image ou d'un DXF n'est pas encore possible : sa poche de fond a besoin d'elles dans le groupe de l'enseigne, qui ne prend que des formes dessinées et des textes
pipeline-sign-round-oval = les mots en rond vont avec le cadre rond, avec de nouveaux mots : choisissez le cadre ovale
pipeline-sign-size = la taille d'une enseigne doit être supérieure à 0 dans les deux sens, reçu { $width } × { $height }
pipeline-sign-size-small = le texte ne tient pas sur une enseigne de { $width } × { $height }, même haut de 1 mm : agrandissez-la, ou retirez des bordures ou de la marge
pipeline-sign-round-size = un texte en rond demande un cadre rond : donnez la même largeur et la même hauteur
pipeline-sign-single-line-style = une police monotrait se grave le long de ses traits : choisissez le style gravé, ou une police à contours pour une enseigne en relief ou en marqueterie
pipeline-sign-engrave-depth = la profondeur de gravure doit être supérieure à 0, reçu { $got }
pipeline-sign-list-empty = la liste ne contient aucune enseigne : une enseigne par ligne
pipeline-sign-list-long = la liste compte { $count } enseignes ; au plus { $most } à la fois
pipeline-sign-list-gap = l'écart entre les enseignes doit être de 0 ou plus, reçu { $got }
pipeline-sign-list-inlay = une liste d'enseignes est gravée ou en relief ; les enseignes en marqueterie se font une à une, chaque bouchon dans son propre panneau
pipeline-sign-list-board = { $count } enseignes demandent un panneau de { $width } × { $height } : ajustez le panneau autour des enseignes, ou agrandissez-le
pipeline-sign-list-layer-letters = { $name } lettres
pipeline-sign-list-layer-borders = { $name } bordures
pipeline-sign-list-layer-outline = { $name } contour
pipeline-sign-words = une enseigne a besoin de quelques mots
pipeline-sign-vbit = l'outil { $tool } n'est pas une fraise en V avec son angle : les lettres et les rainures d'une enseigne se taillent avec une
pipeline-sign-end-mill = l'outil { $tool } n'est pas une fraise droite : une enseigne se découpe avec une
pipeline-sign-border-width = les bordures d'une enseigne ont besoin de leur largeur de rainure, plus de 0, reçu { $got }
pipeline-sign-raised-border = une enseigne en relief a besoin d'une bordure : le fond est vidé à l'intérieur de la plus intérieure
pipeline-sign-relief = la profondeur du fond doit être de plus de 0, reçu { $got }
pipeline-sign-edge = la largeur du chanfrein du bord doit être de plus de 0, reçu { $got }
pipeline-sign-board = l'épaisseur de la planche doit être de plus de 0 et sa marge de 0 ou plus
pipeline-sign-groove-wide = une rainure de { $width } est plus large que ce que la fraise en V { $tool } peut tailler
pipeline-sign-edge-wide = un chanfrein de { $width } est plus que ce que la fraise en V { $tool } peut tailler : { $widest } au plus
pipeline-setup-inlay-plug = Planche du bouchon
pipeline-inlay-vbit = une marqueterie se grave en V : l’outil { $tool } doit être une fraise en V avec un angle
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name } (trous)
pipeline-name-outline-of = { $name } (contour extérieur)
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } et { $outline } sélectionnent leurs formes une par une : les formes ajoutées plus tard au dessin ne sont pas usinées par elles
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = le style « { $style } » usine avec « { $tool } », qui n'est pas dans votre bibliothèque : choisissez un autre outil pour le style
pipeline-style-tool-unknown = le style nomme l'outil { $tool }, qui n'est ni dans votre bibliothèque ni parmi ses propres outils

pipeline-no-model = aucun modèle { $id } dans le projet
pipeline-model-unreadable = le modèle ne peut pas être lu
pipeline-model-unreadable-data = le fichier du modèle { $id } ne peut pas être lu depuis le projet : { $error }
pipeline-model-no-width = le modèle { $id } n'a pas de largeur avec cet axe vers le haut : choisissez un autre axe
pipeline-model-nothing-kept = il ne reste rien du modèle { $id } au-dessus de son niveau de coupe : gardez-en plus
pipeline-model-no-outline = le contour du modèle ne peut pas être dessiné
pipeline-model-read-binary = Modèle { $id } : { $count } triangles (STL binaire), { $x } × { $y } × { $z } lu en { $units }
pipeline-model-read-picture = Modèle { $id } : une image de { $width } × { $height } pixels, lue comme carte de profondeur (blanc en haut)
pipeline-model-read-inflated = Modèle { $id } : une image de { $width } × { $height } pixels, ses formes gonflées
pipeline-model-not-picture = les réglages de carte de profondeur sont pour une image, et ce fichier est un STL
pipeline-model-read-text = Modèle { $id } : { $count } triangles (STL texte), { $x } × { $y } × { $z } lu en { $units }
pipeline-model-dropped = { $count } triangles sans surface ont été écartés
pipeline-model-open = la surface a { $count } arêtes ouvertes : l'outil tombe par chaque trou jusqu'au fond du relief
pipeline-model-large = le modèle fait { $bytes } octets et est gardé dans le projet : le projet grossit d'autant
pipeline-model-placed = Modèle { $id } sur le brut : { $x } × { $y }, { $z } de profondeur ; contour en { $outlines } formes

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = l'outil { $tool } n'est ni une fraise boule ni une fraise droite à rayon de coin : un relief se finit avec l'une d'elles
pipeline-relief-needs-end-mill = un fond ou un détourage demande une fraise droite : donnez-en une, ou une d'ébauche
pipeline-relief-end-mill = l'outil { $tool } n'est pas une fraise droite : le fond ou le détourage se coupe avec une
pipeline-relief-margin = la marge du fond doit être supérieure à 0 et le rayon des coins pas inférieur à 0, reçu { $margin }
pipeline-relief-sink = la profondeur de départ du relief sous la surface du panneau doit valoir 0 ou plus, reçu { $got }
pipeline-relief-nothing = rien dont faire le relief
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = style « { $style } » sur le calque { $layer } : { $operations }
pipeline-rule-skipped = calque { $layer } ignoré pour le style « { $style } » : une opération l’usine déjà
pipeline-rule-failed = style « { $style } » non appliqué au calque { $layer } : { $reason }
pipeline-rule-unmatched = aucune règle de calque ne correspond aux calques { $layers }
pipeline-rule-none = aucun style n’a de règle de calque : donnez d’abord un motif de calque à un style
pipeline-pieces-zero-off = morceau { $piece } : l’origine pièce est hors de sa planche, son origine est donc le coin inférieur gauche de la planche
pipeline-pieces-empty = le morceau { $piece } n’a rien à usiner
pipeline-pieces-no-such = il n’y a pas de morceau { $piece }
pipeline-pieces-split = { $label } est coupé à un joint du morceau { $piece } : la fraise plonge dans la passe à cet endroit
pipeline-pieces-board-larger = le morceau { $piece } demande une planche de { $x } × { $y }, plus grande que les planches de { $board_x } × { $board_y }
pipeline-pieces-none = le montage n’est pas usiné en morceaux

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = Un montage usiné en morceaux ne peut pas être imbriqué : ses morceaux ne prennent pas d’instances
pipeline-nest-two-sided = Un montage recto verso ne peut pas encore être imbriqué : les pièces du verso sont placées d’après celles du recto et resteraient en arrière
pipeline-nest-no-parts = Le montage n’a aucune pièce activée à imbriquer
pipeline-nest-needs-board = La planche suit le dessin ; l’imbrication demande une planche de taille fixe : donnez sa taille (--board 1220x610)
pipeline-nest-no-room = Il ne reste pas de place sur la planche pour imbriquer : une marge de { $margin } ne laisse rien
pipeline-nest-count = { $part } est usinée au moins une fois : désactivez plutôt la pièce
pipeline-nest-not-verified = L’imbrication n’a pas passé les vérifications, un défaut de l’imbrication, et rien n’a été changé : { $reason }
pipeline-nest-surface-travel = Le surfaçage de la planche s’étend sur { $reach } le long de { $axis }, au-delà de la course de la machine de { $travel } : réduisez la planche ou désactivez le surfaçage
pipeline-nest-board-fails = La planche ne passe pas les contrôles avant même qu’une pièce soit placée, rien n’a donc été imbriqué : { $reason }
pipeline-nest-done = { $placed } sur { $count } placées, sur { $width } × { $height } de la planche de { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = Aucune meilleure imbrication trouvée ; la planche reste telle quelle.
pipeline-nest-unplaced = { $part }, instance { $instance } est plus grande qu’un panneau vide : désactivée
pipeline-nest-all-summary = Tous les montages imbriqués à nouveau : { $placed } placées, panneaux utilisés : { $boards }
pipeline-nest-all-unchanged = Tous les montages imbriqués à nouveau : aucune meilleure imbrication trouvée ; les panneaux restent tels quels.
pipeline-nest-all-board = { $board } : { $count } placées
pipeline-nest-all-board-made = { $board }, un nouveau panneau : { $count } placées
pipeline-nest-all-empty = { $board } est vide maintenant : rien n’y est usiné
pipeline-nest-all-none = aucun montage ne peut être imbriqué : chacun est un dos, en a un, est usiné en morceaux ou suit le dessin
pipeline-nest-overflow = { $count } de plus sur { $board }
pipeline-nest-overflow-made = { $count } de plus sur { $board }, un nouveau brut comme le premier
pipeline-nest-board-fixed = La planche suivait le dessin ; elle fait maintenant { $width } × { $height }, son coin à l’origine du dessin
pipeline-nest-travel = La planche mesure { $board } en { $axis }, la machine se déplace de { $travel } : seule cette partie est utilisée

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = n'importe quel brut
pipeline-part-stock-moved = { $part } est usinée dans { $stock } : { $board }
pipeline-part-stock-made = { $board } ({ $stock }) créé pour { $part }
pipeline-part-stock-nowhere = La pièce { $id } n’a aucun montage de son brut où aller : elle n’en demande aucun ou y est déjà
pipeline-part-wrong-stock = { $part } doit être usinée dans { $wants }, mais ce brut est { $board }
pipeline-mirror-line = l'axe de symétrie a besoin de deux points différents
pipeline-mirror-joined = { $count ->
    [one] 1 moitié a été jointe
   *[other] { $count } moitiés ont été jointes
} à son image en miroir en une forme fermée
pipeline-layer-empty = un calque a besoin d’un nom
pipeline-points-already = S{ $id } a déjà des points à modifier : sélectionnez-la et faites-les glisser, ou utilisez son formulaire

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } n'est pas une spline ouverte : seule une spline ouverte a des extrémités à orienter
pipeline-along-nothing = Rien ne finit au { $end ->
    [start] premier
   *[end] dernier
} point de S{ $id } à suivre : une ligne, un arc, une polyligne ou une spline doit finir exactement là
pipeline-along-several = { $count } formes finissent au { $end ->
    [start] premier
   *[end] dernier
} point de S{ $id } : laquelle suivre serait deviné ; saisissez plutôt l'angle
