# Messages of the planner (crates/chipload-toolpath): rules a project must meet before it
# can be cut. Most are shown after the operation's label, as "Operation 3 (Outline): …";
# see job-operation-problem. Words in the texts that name fields or values of the project
# file (safe_z, z_zero, max_feed, entry: ramp, center_cutting, …) are written in the file
# that way and are never translated. A length or feed argument brings its own unit
# ("12.5 mm", "1200 mm/min").

## The project as a whole

toolpath-no-operations = Le projet n'a aucune opération
toolpath-all-disabled = Toutes les opérations sont désactivées : rien à usiner
# $tool is a tool's number.
toolpath-tool-undefined = L'outil { $tool } n'est pas défini dans le projet
# Under the tool's spindle speed field.
toolpath-no-rpm-short = aucune vitesse de broche
toolpath-no-rpm = L'outil { $tool } n'a pas de vitesse de broche (rpm)
# Under the machine's safe height; $top is the height of the stock's top.
toolpath-safe-z-short = doit être au-dessus du dessus du brut (Z { $top })
# $zero is "top" or "bottom", as written in the project file.
toolpath-safe-z = safe_z { $safe } doit être au-dessus du dessus du brut (Z { $top }) ; z_zero vaut '{ $zero }'

## Depths and sizes

# $below is how far below the stock's bottom it goes, $allowed the setting "max depth
# below stock".
toolpath-too-deep = la profondeur finale { $end } descend { $below } sous le brut ({ $thickness } d'épaisseur), plus que les { $allowed } permis (Prof. max sous le brut)
toolpath-clearance-radius = la surcote { $clearance } doit être inférieure au rayon de l'outil { $radius }
toolpath-finish-radius = l'épaisseur de finition { $stock } doit être inférieure au rayon de l'outil { $radius }
toolpath-tab-height = la hauteur des attaches { $height } doit être inférieure à la profondeur de coupe { $cut } (profondeur finale moins profondeur de départ)
# $field is "feed" or "plunge_feed", as written in the project file.
toolpath-max-feed = { $field } { $feed } dépasse max_feed de la machine { $max }
toolpath-helix-for-path = l'entrée en hélice est pour les poches ; un suivi de tracé peut entrer en rampe (entry: ramp)
toolpath-helix-for-chamfer = l'entrée en hélice est pour les poches ; un chanfrein peut plonger ou entrer en rampe (entry: ramp)
toolpath-helix-radius = le rayon d'hélice { $radius } doit être inférieur au rayon de l'outil { $tool_radius }, sinon un noyau reste debout au milieu
# $most is a number of tool diameters, $longest that as a length.
toolpath-lead-radius = le rayon d'approche { $radius } dépasse { $most } × le diamètre de l'outil ({ $longest })

## Tools

# $tool is a tool's number, $type a kind of tool (job-tool-type).
toolpath-surface-endmill = l'outil { $tool } est de type { $type } ; un surfaçage a besoin d'une fraise
toolpath-vcarve-vbit = la gravure en V a besoin d'une fraise en V, l'outil { $tool } est de type { $type }
toolpath-chamfer-vbit = un chanfrein a besoin d'une fraise en V, l'outil { $tool } est de type { $type }
toolpath-vbit-no-angle = l'outil { $tool } est une fraise en V sans angle ; réglez son angle
toolpath-pocket-endmill = les poches ont besoin d'une fraise, l'outil { $tool } est de type { $type }
toolpath-path-drill = l'outil { $tool } est un foret, qui ne peut pas suivre un tracé ; utilisez une fraise ou une fraise en V
toolpath-holes-vbit = l'outil { $tool } est une fraise en V, qui ne peut pas usiner de perçages ; utilisez un foret ou une fraise
# $method is the holes' method as written in the project file, "drill" or "bore"; $type
# a kind of tool with its article (job-tool-type-article).
toolpath-holes-method = la méthode est { $method ->
    [drill] drill, qui demande un foret
   *[bore] bore, qui demande une fraise
} ; l'outil { $tool } est { $type }
# Angles in degrees.
toolpath-flank-not-centre-cutting = l'outil { $tool } ne coupe pas au centre et les flancs des attaches ({ $flank }°) sont plus raides que l'angle de rampe ({ $ramp }°) ; descendre un flanc est une rampe, rendez-les donc au plus aussi raides que { $ramp }°
toolpath-plunge-not-centre-cutting = l'outil { $tool } ne coupe pas au centre et cette opération plonge à la verticale ; entrez plutôt en rampe (entry: ramp) ou utilisez un outil qui coupe au centre
toolpath-ramp-too-short = l'outil { $tool } ne coupe pas au centre, il ne descend en rampe que le long d'un tracé au moins aussi long que son diamètre ({ $diameter }) ; celui-ci fait { $length } : utilisez un outil qui coupe au centre

## Rest machining

# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-tool = reprise après l'outil { $tool }, que le projet n'a pas
toolpath-rest-not-endmill = reprise après l'outil { $tool }, de type { $type } ; l'outil d'une poche est une fraise
# Two tool diameters.
toolpath-rest-not-larger = la reprise après l'outil { $tool } ({ $large }) demande un outil plus gros que celui de cette poche ({ $small })
toolpath-rest-dogbones = les dogbones et la reprise des restes ne peuvent pas encore être combinés ; mettez les dogbones sur la poche du gros outil
toolpath-rest-passes-dogbones = les dogbones et les passes de reprise ne peuvent pas encore être combinés ; les coins en dogbone n'ont pas besoin de reprise
toolpath-rest-pass-no-tool = l'outil { $tool } n'est pas défini dans le projet
toolpath-rest-pass-endmill = l'outil { $tool } est de type { $type } ; une passe de reprise usine avec une fraise
toolpath-rest-pass-larger = l'outil { $tool } ({ $diameter }) doit être plus petit que l'outil { $before } ({ $before_diameter }) qui le précède
toolpath-rest-pass-no-rpm = l'outil { $tool } n'a pas de vitesse de broche (rpm)
toolpath-floor-pass-endmill = l'outil { $tool } est de type { $type } ; une passe de fond usine avec une fraise
toolpath-floor-no-fit = contours { $contours } : la fraise droite de { $diameter } n'entre pas dans le fond ; la fraise en V le dégage le long de la ligne médiane

## Planning notes: warnings that don't stop the G-code

# A note about an operation after its label ("Operation 3 (Outline): …"); $note is one
# of the notes below.
toolpath-labelled = { $label } : { $note }
# A note about one contour of an operation: "Operation 3 (Outline), contour #4: …".
toolpath-labelled-contour = { $label }, contour #{ $contour } : { $note }
# Lists built one item at a time: "1, 2, 3" and "1, 2 and 3". $list is the items so far.
toolpath-comma = { $list }, { $item }
toolpath-and = { $list } et { $last }
# An operation's number in a list of operations.
toolpath-number = { $number }
# An operation's number and its kind in a list: "3 (pocket)".
toolpath-operation-kind = { $number } ({ $kind ->
    [profile] contour
    [pocket] poche
    [vcarve] gravure en V
    [path] suivi de tracé
    [chamfer] chanfrein
    [flute] cannelure
    [pattern] motif
    [prism] prisme
    [moulding] moulure
    [holes] perçages
    [relief] relief
   *[surface] surfaçage
})
# $layers is the contour's layer names, $from and $to its two ends ("(10.000, 5.000) mm").
toolpath-skipped-open = contour ouvert #{ $contour } sur { $layers } de { $from } à { $to } ignoré
toolpath-into-spoilboard = usine { $below } sous le brut (dans le martyr)
# A cut with Through ticked: deeper than the stock on purpose, said as a plain note.
toolpath-through-spoilboard = usine à travers, { $below } dans le martyr
toolpath-through-corner = ne descend que de { $below } sous la planche, moins que le rayon de coin de l'outil ({ $radius }) : le coin arrondi laisse un congé le long de l'arête inférieure qui peut retenir la pièce ; descendez d'au moins { $radius }
toolpath-corner-ridges = le pas latéral est plus large que le fond plat de l'outil ({ $flat }) : des crêtes jusqu'à { $ridge } de haut restent sur le fond
# $operations lists operation numbers with their kind: "1 (pocket), 3 (profile) and 4 (holes)".
toolpath-plunge-unknown = L'outil { $tool } n'est pas marqué center_cutting et { $count ->
    [one] l'opération { $operations } plonge
   *[other] les opérations { $operations } plongent
} à la verticale : assurez-vous qu'il coupe au centre, ou entrez en rampe (entry: ramp)
# $operations is a list of operation numbers ("1, 2 and 4"); $label the surface's label.
toolpath-surface-after = { $label } surface le brut après que { $count ->
    [one] l'opération { $operations } l'a usiné
   *[other] les opérations { $operations } l'ont usiné
} : le surfaçage vient d'habitude en premier
toolpath-surface-twice = { $label } surface toute la planche de nouveau après l'opération { $other } : un surfaçage de planche par montage suffit d'habitude
# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-earlier = reprise après l'outil { $tool }, mais aucune poche précédente n'usine ces formes avec lui aussi profond ; le reste de la poche ne sera pas usiné
toolpath-rest-pass-plunge = plonge à la verticale avec l'outil { $tool }, qui n'est pas marqué comme coupant au centre ; utilisez une hélice ou une rampe s'il ne coupe pas au centre
# $groups is how many separate runs of operations use the tool; $operations their numbers
# ("1, 2, 5").
toolpath-tool-returns = L'outil { $tool } est utilisé en { $groups } groupes (opérations { $operations }) ; les placer les unes à la suite des autres évite un changement d'outil
toolpath-vbit-angle-unknown = L'outil { $tool } est une fraise en V sans angle : sa largeur de coupe n'est pas connue, un contour la décale donc de tout son rayon et la simulation la prend à 90° ; réglez son angle
toolpath-vbit-no-tip = l'outil { $tool } n'a pas de diamètre de pointe ; la gravure en V le considère comme pointu
# Angles in degrees.
toolpath-flank-unknown-centre-cutting = les flancs des attaches ({ $flank }°) sont plus raides que l'angle de rampe ({ $ramp }°) ; l'outil { $tool } n'est pas marqué center_cutting, assurez-vous qu'il coupe au centre

## Planning notes: profiles

# $loops is how many separate loops the contour is cut as.
toolpath-narrow-loops = l'outil ne passe pas par une partie étroite ; usiné en { $loops } boucles séparées, et de la matière reste entre elles
# $point is a start point the user set ("(10.000, 5.000) mm").
toolpath-start-far-contour = le point de départ { $point } est à { $distance } du contour #{ $contour } ; le point le plus proche est utilisé
toolpath-start-twice-contour = le point de départ { $point } est aussi sur le contour #{ $contour }, qui en a déjà un ; il est ignoré
toolpath-tabs-inside = des attaches sur un contour intérieur retiendront la chute découpée
# $contours is a list of contour numbers ("#3, #4").
toolpath-tabs-on-curves = certaines attaches des contours { $contours } sont sur un coin ou une courbe (aucune partie droite à proximité)
# $pairs lists the tabs that meet, by number ("1 and 2, 3 and 4"); $flank is in degrees.
toolpath-tabs-joined = les attaches { $pairs } se rejoignent sous leur sommet (flancs à { $flank }°) : elles tiennent comme une seule attache plus longue
toolpath-finish-lap-cuts = le tour de finition usine jusqu'à { $most } dans les coins ou les parties étroites (épaisseur de finition { $stock })
toolpath-pocket-finish-narrow = la poche est trop étroite près de { $at } pour l'ébaucher en laissant { $wall } sur les parois : réduisez la surépaisseur des parois ou utilisez un outil plus petit
toolpath-pocket-finish-roughing = ébauche en laissant { $wall } sur les parois
# $style is the operation's corner style.
toolpath-corner-unreached = coin en { $point } : l'outil ne peut pas l'atteindre ; { $style ->
    [dogbone] pas de dogbone
   *[tbone] pas de T-bone
}

## Planning notes: pockets
## $contours is a list of contour numbers ("#3, #4"): the pocket's boundary and its islands.

toolpath-corners-not-rounded = contours { $contours } : coins des tours non arrondis ; les arrondir laisserait de la matière
toolpath-pocket-narrow = contours { $contours } : l'outil ne passe pas par une partie étroite ; évidé en { $areas } zones, et de la matière reste entre elles
# $width is a number without its unit; $height brings the unit; $near is a point.
toolpath-uncut = contours { $contours } : matière non usinée à { $count ->
    [one] { $count } endroit
   *[other] { $count } endroits
}, la plus grande d'environ { $width } x { $height } près de { $near } ; réduisez le pas latéral pour l'enlever
toolpath-lead-reduced = contours { $contours } : rayon d'approche réduit à { $used } (pas de place pour { $radius })
toolpath-no-lead = contours { $contours } : pas de place pour une approche (pas même { $least }) ; la paroi est usinée sans approche
toolpath-helix-reduced = contours { $contours } : rayon d'hélice réduit à { $used } (pas de place pour { $radius })
toolpath-no-helix-room = contours { $contours } : pas de place pour une hélice (pas même { $least }) ; entrée en rampe à la place
toolpath-no-helix-narrow = contours { $contours } : pas de place pour une hélice (la poche est trop étroite) ; entrée en rampe à la place
toolpath-no-helix-way = contours { $contours } : pas de place pour une hélice (son chemin vers le premier parcours passe par une paroi ou un îlot) ; entrée en rampe à la place
toolpath-start-far-wall = contours { $contours } : le point de départ { $point } est à { $distance } de la paroi ; le point le plus proche est utilisé
toolpath-start-twice-wall = contours { $contours } : le point de départ { $point } est sur une paroi qui en a déjà un ; il est ignoré
toolpath-rest-nothing-left = le plus gros outil atteint toute la poche ; il ne reste rien à reprendre
# $width is a number without its unit; $height brings the unit.
toolpath-rest-too-small = reprise des restes : la matière à { $count ->
    [one] { $count } endroit
   *[other] { $count } endroits
} est trop petite aussi pour cet outil (la plus grande d'environ { $width } × { $height })

## Planning notes: V-carving, follow paths and holes

# $across is the V-bit's diameter, $cap the deepest it carves, $wide the widest stroke it
# carves at that depth, $need the depth the widest stroke needs.
toolpath-vcarve-floor-left-bit = contours { $contours } : plus larges que ce qu'atteint la fraise en V ({ $across } de diamètre) à au plus { $cap } de profondeur ({ $wide } en surface) : elle taille les flancs, et le fond entre eux reste à la surface. Ajoutez une passe de fond avec une fraise droite pour le dégager
toolpath-vcarve-floor-left = contours { $contours } : plus larges que ce qu'atteint une gravure d'au plus { $cap } de profondeur ({ $wide } en surface) : la fraise en V taille les flancs, et le fond entre eux reste à la surface. Ajoutez une passe de fond avec une fraise droite pour le dégager
toolpath-vcarve-floor-cleared = contours { $contours } : avec la fraise droite de { $diameter }, { $cleared } % du fond est dégagé ; une d'au plus { $largest } le dégagerait entièrement
toolpath-vcarve-floor-cleared-none = contours { $contours } : avec la fraise droite de { $diameter }, { $cleared } % du fond est dégagé ; certaines parties sont trop étroites pour toute fraise droite
toolpath-vcarve-floor-rings = contours { $contours } : la fraise en V dégage le fond que laisse la fraise droite en anneaux espacés de { $step }, { $length } de coupe
# $narrow is a length of centre line, $tip the V-bit's tip diameter.
toolpath-vcarve-narrow = contours { $contours } : { $narrow } de ligne médiane sont plus étroits que la pointe ({ $tip }) et ne sont pas gravés
toolpath-plug-too-deep = un bouchon de marqueterie tient au plus { $deepest } de profondeur avec la fraise en V { $tool }, reçu { $got }
toolpath-plug-copies = un bouchon de marqueterie usine toute la planche, sa pièce ne peut donc pas avoir d'instances
toolpath-plug-floor-wide = la fraise droite de la passe de fond (outil { $tool }) est plus large que la fraise en V { $bit } : aux bords de la planche du bouchon, elle usinerait hors de la planche. Prenez une fraise plus petite
toolpath-plug-no-floor = bouchon de marqueterie sans passe de fond : la planche entre les parois reste debout et le bouchon n’entrera pas. Ajoutez une passe de fond
toolpath-plug-no-pocket = bouchon de marqueterie : aucune poche pour lui dans un autre montage (une gravure en V des mêmes formes avec une fraise à { $angle }°)
toolpath-plug-wont-seat = bouchon de marqueterie : sa poche fait { $pocket } de profondeur, pas plus que la face du bouchon ({ $face }) : le bouchon toucherait le fond de la poche avant que les parois se rencontrent
toolpath-plug-pocket-kinks = bouchon de marqueterie : sa poche ignore les angles de moins de { $degrees }°, les deux ne s’y rejoignent pas
toolpath-plug-not-mirrored = bouchon de marqueterie : sa pièce n’est pas en miroir, le bouchon entrerait à l’envers. Mettez la pièce en miroir de gauche à droite
toolpath-plug-gap = bouchon de marqueterie : un jeu de colle de { $gap } est petit (moins de { $least }) : le dos du bouchon pourrait toucher la planche avant ses parois
toolpath-plug-thin-back = bouchon de marqueterie : il ne reste que { $back } de planche sous le canal (moins de { $least })
toolpath-plug-flat-tip = bouchon de marqueterie : la pointe de la fraise en V fait { $tip } de large, le bouchon et la poche ne se rejoignent donc pas tout à fait à moins de { $short } d’un angle droit ; la colle et le serrage le compensent
toolpath-inlay-pocket-no-floor = poche de marqueterie : sans passe de fond, le fond de ses traits larges reste à la surface et le bouchon ne peut pas entrer. Ajoutez une passe de fond
toolpath-inlay-pocket-floor = poche de marqueterie : sa passe de fond laisse une partie du fond debout, jusqu’à { $top } sous la surface, plus haut que la face du bouchon ({ $face }) : le bouchon pourrait y reposer avant que les parois se rencontrent. Prenez une fraise droite plus petite pour la passe de fond
toolpath-plug-floor-left = bouchon de marqueterie : sa passe de fond laisse une partie du canal debout, jusqu’à { $top } sous la surface, plus haut que son niveau de contour ({ $outline }) : retourné, cela entrerait dans la planche. Prenez une fraise droite plus petite pour la passe de fond
toolpath-path-too-short = le contour #{ $contour } est trop court pour être suivi ({ $length }) ; ignoré
toolpath-groove-no-angle = l'outil { $tool } est une fraise en V sans angle : la largeur de la rainure est inconnue
toolpath-groove-width = la rainure en V fait { $width } de large en haut
toolpath-flute-width = la cannelure fait { $width } de large en haut
toolpath-flute-closed = contour fermé #{ $contour } ignoré : une cannelure suit des formes ouvertes (un suivi de tracé taille une rainure fermée)
toolpath-flute-ramps-shortened = le contour #{ $contour } fait { $length }, moins que ses deux rampes : toutes deux raccourcies en proportion
toolpath-pattern-overlap = l'espacement ({ $spacing }) est plus étroit qu'une rainure ({ $width }) : les rainures se chevauchent
toolpath-pattern-too-narrow = le contour #{ $contour } est trop étroit pour le motif : rien n’y est taillé
toolpath-pattern-too-many = plus de { $most } rainures : élargissez l'espacement
toolpath-pattern-width = chaque rainure fait { $width } de large en haut
toolpath-prism-flat-top = le contour #{ $contour } est plus large que la fraise en V ne peut former d'arête : ses bords descendent à { $deepest } et son milieu reste plat
toolpath-prism-close = la tranchée du contour #{ $contour } atteint le contour #{ $other } : son bord y descend de { $deeper } de plus ; fixez une profondeur maximale ou écartez les formes
toolpath-prism-vbit = un prisme demande une fraise en V, l’outil { $tool } est { $type }
toolpath-prism-deepest = le bord le plus profond est à { $depth }
toolpath-prism-below-stock = le bord le plus profond est à { $depth }, sous le brut ({ $thickness }) : fixez une profondeur maximale ou prenez une fraise en V plus ouverte
toolpath-vcarve-below-stock = la gravure descend à { $depth }, sous le brut ({ $thickness }) de plus que les { $allowed } permis (profondeur max sous le brut) : fixez une profondeur finale plus petite
toolpath-vcarve-passes-over = la gravure descend au plus à { $depth } : ses { $count } passes se partagent cette profondeur
toolpath-moulding-no-width = le profil n’a pas de largeur en travers du tracé
toolpath-moulding-too-wide = le profil fait { $width } de large : au plus { $most }
toolpath-moulding-profile-shape = la forme S{ $shape } ne peut pas servir de profil : absente ou fermée (dessinez une forme ouverte pour la section)
toolpath-moulding-stepover = le pas ({ $stepover }) est plus large que l’outil ({ $diameter })
toolpath-moulding-bridge = l’outil n’atteint pas tout le profil (une courbe plus serrée que lui) : il reste jusqu’à { $gap } au-dessus
toolpath-moulding-offset = décalage du tracé de la moulure
toolpath-moulding-offset-near = un décalage du tracé de la moulure est trop près du tracé en ({ $x }, { $y })
toolpath-moulding-tool = une moulure demande une fraise hémisphérique ou une fraise droite, l’outil { $tool } est { $type }
toolpath-moulding-below-stock = le profil descend à { $depth }, sous le brut ({ $thickness })
toolpath-moulding-deepest = le profil fait { $depth } de profondeur, en { $passes } passes
toolpath-path-past-cone = une fraise en V ne coupe pas plus profond que son cône, ici { $deepest }, sinon sa queue frotte ; ce tracé descend à { $depth } : réduisez la profondeur ou prenez une fraise droite
toolpath-chamfer-past-cone = l'outil { $tool } fait un chanfrein d'au plus { $widest }, sinon sa queue frotte ; celui-ci fait { $width } : réduisez-le ou prenez une fraise en V plus large
toolpath-holes-not-circles = { $count ->
    [one] { $count } forme qui n'est pas un cercle ignorée
   *[other] { $count } formes qui ne sont pas des cercles ignorées
}
# $diameter is the holes' diameter, $tool the tool's, $within how far they may differ.
toolpath-holes-not-drill-size = { $count ->
    [one] perçage de { $diameter } : pas au diamètre du foret de { $tool } (à { $within } près) ; non percé
   *[other] { $count } perçages de { $diameter } : pas au diamètre du foret de { $tool } (à { $within } près) ; non percés
}
toolpath-holes-too-small-to-bore = { $count ->
    [one] perçage de { $diameter } : trop petit pour être alésé par l'outil de { $tool } (à partir de { $smallest }) ; non usiné
   *[other] { $count } perçages de { $diameter } : trop petits pour être alésés par l'outil de { $tool } (à partir de { $smallest }) ; non usinés
}
toolpath-holes-core = { $count ->
    [one] { $count } perçage laisse
   *[other] { $count } perçages laissent
} un noyau libre (perçage de plus de deux fois le diamètre de l'outil) ; maintenez-le ou utilisez une poche

## Errors: why no toolpath could be made

toolpath-error-cancelled = Calcul annulé
# An error after where it happened: $context is an operation's label, or one of the
# context texts below.
toolpath-error-context = { $context } : { $error }
toolpath-error-label-contour = { $label }, contour #{ $contour }
# $part is a part's name, $copy the instance's number.
toolpath-error-part-copy = pièce { $part }, instance { $copy }
toolpath-error-copy = instance { $copy }
# $at is an operation's number in the cut list ("3", "3.1" for a rest pass).
toolpath-error-no-operation = Aucune opération { $at } dans le projet

## Errors: selecting shapes

# $shapes are shape numbers ("S4, S7").
toolpath-error-shape-missing = la forme { $shapes } ne fait partie d'aucun contour (supprimée, ou segment en double ou de longueur nulle supprimé à l'import)
toolpath-error-construction = { $shapes } est une géométrie de construction : elle n'est jamais usinée. Faites-en une forme ordinaire, ou choisissez d'autres formes
# $layers are layer names, separated by commas.
toolpath-error-partly-selected = le contour #{ $contour } n'est que partiellement sélectionné (calques { $layers }) ; corrigez le dessin ou la sélection
# $reason is why the drawing's contour can't be machined, as the DXF import found it (in English).
toolpath-error-contour-invalid = le contour #{ $contour } n'est pas valide : { $reason }
# $selector is what the operation selects, built from the toolpath-error-selector texts.
toolpath-error-selects-nothing = la sélection { $selector } ne correspond à rien
# $contours are contour numbers ("#3, #4").
toolpath-error-selects-open = la sélection { $selector } ne correspond qu'à des contours ouverts ({ $contours }) ; cette opération a besoin de contours fermés ; un Suivi de tracé taille les formes ouvertes, le texte monotrait aussi
toolpath-error-selector-layer = calque '{ $layer }'
toolpath-error-selector-shapes = formes { $shapes }
toolpath-error-selector-and = { $first } et { $second }
# $id is the number of a DXF, a picture or a text in the project.
toolpath-error-selector-dxf = DXF { $id }
toolpath-error-selector-image = image { $id }
toolpath-error-selector-text = texte { $id }
toolpath-error-selector-model = modèle { $id }
# $shapes are the shapes left out ("S3, S5").
toolpath-error-selector-but = { $source } sauf { $shapes }
toolpath-error-selector-of = { $what } de { $source }
# $a and $b are contour numbers.
toolpath-error-same-shape = les contours #{ $a } et #{ $b } sont la même forme ; n'en sélectionnez qu'un

## Errors: operations and tools

toolpath-error-pass-depths = les profondeurs doivent respecter 0 <= début ({ $start }) < fin ({ $end }) et step_down ({ $step_down }) doit être positif
# $tool is a tool's number.
toolpath-error-rest-tool = reprise après l'outil { $tool }, que le projet n'a pas
# $diameter is the hole's, $tool the tool's diameter.
toolpath-error-blind-bore = le perçage de { $diameter } est borgne et fait plus de deux fois l'outil de { $tool } ; utilisez une poche
# $tool is the tool's number, $type its kind as written in the project file (endmill, drill, vbit).
toolpath-error-no-hole-fits = aucun cercle sélectionné ne peut être usiné avec l'outil { $tool } ({ $type } de { $diameter })
toolpath-error-no-hole-drill-size = aucun cercle sélectionné ne peut être usiné avec l'outil { $tool } ({ $type } de { $diameter }) : un foret perce les cercles de sa taille (à { $within } près), et { $count ->
    [one] le cercle fait { $least }
   *[other] les cercles font de { $least } à { $most }
}
toolpath-error-no-hole-to-bore = aucun cercle sélectionné ne peut être usiné avec l'outil { $tool } ({ $type } de { $diameter }) : il alèse les trous à partir de { $smallest }, et { $count ->
    [one] le cercle fait { $least }
   *[other] les cercles font de { $least } à { $most }
}
toolpath-holes-deep-no-pecks = percé à { $depth } de profondeur d'un coup, plus de 3 × le foret : les copeaux peuvent bourrer et le foret se coincer ; percez par débourrages (un diamètre, { $peck }, est un début courant)
toolpath-error-no-depth = aucune profondeur à usiner
toolpath-error-no-angle = l'outil { $tool } n'a pas d'angle
# $got is an angle in degrees, without its unit.
toolpath-error-vbit-angle = l'angle de la fraise en V doit être supérieur à 0 et inférieur à 180 degrés, reçu { $got }
# $got is a length, without its unit.
toolpath-error-stepover = le pas latéral doit être positif, reçu { $got }

## Errors: profiles, ramps and tabs

toolpath-error-ring-no-length = un tour de contour n'a pas de longueur
toolpath-error-lap-no-course = un tour de paroi n'a pas de trajet
# $angle is in degrees, without its unit; $length is how far the ring goes around.
toolpath-error-ring-ramp = Le tour est trop court pour descendre de { $drop } en rampe à { $angle }° ({ $length } de tour) ; utilisez un angle de rampe plus raide, ou une plongée verticale avec un outil qui coupe au centre
# $reach is how much of the path the ramp may use.
toolpath-error-ramp-reach = Le parcours est trop court pour descendre de { $drop } en rampe à { $angle }° (seulement { $reach } disponibles pour la rampe) ; utilisez un angle de rampe plus raide, ou une plongée verticale avec un outil qui coupe au centre
toolpath-error-path-ramp = Le parcours est trop court pour descendre de { $drop } en rampe à { $angle }° ({ $length } de long) ; utilisez un angle de rampe plus raide, ou une plongée verticale avec un outil qui coupe au centre
# $angle is in degrees, without its unit.
toolpath-error-helix-turns = une hélice de rayon { $radius } à { $angle }° demanderait { $turns } tours pour descendre de { $drop } ; utilisez un rayon plus grand ou un angle plus raide
# $offset is how far inside the line the tool's centre would run.
toolpath-error-tool-does-not-fit = L'outil ne passe pas à l'intérieur du contour (son centre passerait à { $offset } à l'intérieur de la ligne)
toolpath-error-offset-verification = Le décalage a échoué à la vérification (parcours pas à un rayon d'outil du contour) ; le contour est peut-être dégénéré
# $farthest is how far the finishing lap runs from the roughing path.
toolpath-error-roughing-reach = l'ébauche ne peut pas atteindre une partie de la paroi (le tour de finition passe à { $farthest } du parcours d'ébauche, un rayon d'outil ou plus) : utilisez une épaisseur de finition plus faible ou un outil plus petit
# $fits is how many tabs would fit.
toolpath-error-tabs-fit = { $count ->
    [one] { $count } attache de { $width } ne tient pas
   *[other] { $count } attaches de { $width } ne tiennent pas
} sur un parcours de { $length } ({ $fits ->
    [0] pas même une ne tient
   *[other] il en tient au plus { $fits }
})
toolpath-tab-on-start = l'attache en { $at } recouvre le départ du tour ou s'en approche à moins d'un demi-diamètre d'outil, là où chaque passe plonge ; déplacez l'attache ou le départ du tour
toolpath-tabs-too-close = les attaches en { $at } et { $other } sont trop proches : il faut leur largeur plus deux diamètres d'outil entre leurs centres
toolpath-tab-no-ring = { $label } : l'attache placée en { $at } n'est plus sur aucun de ses contours (le dessin a changé ?) ; déplacez-la ou retirez-la
# $from is a distance along the ring without its unit, $to one with it.
toolpath-error-tab-carry = impossible de reporter une attache ({ $from } à { $to } le long du tour) sur le tour d'ébauche
# $what is one of the three texts after it.
toolpath-error-tab-verification = Le parcours avec attaches a échoué à la vérification : { $what }
# $z is a height, $at a distance along the ring.
toolpath-error-tab-below = Z{ $z } à { $at } le long du tour est sous l'attache
toolpath-error-tab-back = l'outil revient en arrière le long du tour à { $at }
toolpath-error-tab-end-below = Z{ $z } à la fin de l'attache, { $end } le long du tour, est sous le dessus de l'attache Z{ $top }
# $label is the operation's label; $at the corner's point.
toolpath-error-corner-leg = { $label } : le trajet au coin { $at } n'est pas entré dans le tour en aller-retour
toolpath-corner-cuts = { $label } : le { $style ->
    [dogbone] dogbone
   *[tbone] T-bone
} au coin { $at } entame aussi le contour #{ $contour } : vérifiez la pièce à cet endroit, ou choisissez autre chose pour ce coin
toolpath-corner-cuts-own = { $label } : le { $style ->
    [dogbone] dogbone
   *[tbone] T-bone
} au coin { $at } entame aussi une autre paroi de son propre contour #{ $contour } : vérifiez la pièce à cet endroit, ou choisissez autre chose pour ce coin (un T-bone le long de l'autre paroi, ou arrondi)
toolpath-corner-choice-unmatched = { $label } : le coin choisi en { $at } n'est plus un coin de ses formes (le dessin a changé ?) ; retirez le choix ou choisissez à nouveau
# $x and $y are a point's coordinates, without their unit.
toolpath-error-arc-off-circle = sortie en arcs : ({ $x }, { $y }) n'est pas sur le cercle auquel il est rattaché

## Errors: pockets

# $contours are contour numbers ("#3, #4"): the pocket's boundary and its islands.
toolpath-error-islands-enclose = contours { $contours } : des îlots qui se chevauchent enferment une zone entre eux, ce que les poches ne gèrent pas encore
toolpath-error-pocket-no-fit = contours { $contours } : l'outil (diamètre { $diameter }) ne passe pas dans la poche
toolpath-error-pocket-no-fit-clearance = contours { $contours } : l'outil (diamètre { $diameter }, surcote { $clearance }) ne passe pas dans la poche
toolpath-error-not-nested = contours { $contours } : les décalages de la poche ne sont pas imbriqués
toolpath-error-too-many-rings = contours { $contours } : plus de { $most } tours de poche
toolpath-error-pocket-verification = contours { $contours } : le parcours de poche a échoué à la vérification (trop près d'une paroi ou d'un îlot) ; le dessin est peut-être dégénéré
toolpath-error-nothing-to-clear = Rien à évider : les îlots sélectionnés couvrent les contours extérieurs sélectionnés (contours { $contours })
toolpath-error-island-outside = le décalage de poche a produit un îlot en dehors de toute zone
toolpath-error-shrink-hole = le décalage de poche a créé un trou en rétrécissant une seule boucle
toolpath-error-open-loop = le décalage de poche a renvoyé une boucle ouverte là où une fermée était attendue
toolpath-error-rest-outside = la zone de reprise des restes est en dehors de la poche
toolpath-error-left-hole-outside = matière restante : un trou en dehors de toute pièce
toolpath-error-left-holes-enclose = matière restante : des trous enferment une zone
toolpath-error-left-wrong-area = matière restante : une opération booléenne a donné une mauvaise surface
toolpath-error-left-invalid = matière restante : géométrie non valide venant de la bibliothèque de décalage

## Errors: V-carving, centre lines and letters

# What a centre line is for, inside the texts below.
toolpath-error-medial-name = { $name ->
    [vcarve] de gravure en V
   *[centre-line] médiane
}
# $name is toolpath-error-medial-name; $error the Voronoi library's own words.
toolpath-error-medial-failed = contours { $contours } : la ligne médiane { $name } n'a pas pu être construite ({ $error }) ; le contour se touche-t-il ou se croise-t-il ?
toolpath-error-medial-cell = ligne médiane { $name } : une cellule sans sa corde
# $reach is how far from the origin the centre line works.
toolpath-error-medial-far = un contour { $name } en { $at } est trop loin de l'origine du dessin (la ligne médiane fonctionne à ±{ $reach } près)
toolpath-error-medial-step = La ligne médiane { $name }
toolpath-error-vcarve-verification = contours { $contours } : la vérification de la gravure en V a échoué : la coupe croiserait le contour près de { $at }
toolpath-error-join-gave = la fusion de deux contours qui se chevauchent a donné { $outlines } contours
toolpath-error-join-changed = la fusion de contours qui se chevauchent a changé ce qui est rempli près de { $at }
toolpath-error-joined-cross = les contours fusionnés se croisent
toolpath-error-outline-unreadable = un contour que la bibliothèque de géométrie ne peut pas lire

## Errors: instances and parts

# $width is the cut's width; $got the pitch, without its unit.
# $copy and $other_copy are instances' numbers; the X and Y numbers are without their unit.
# $part and $other_part are parts' names; $x0 and $y0 are without their unit.
toolpath-error-parts-overlap = L’instance { $copy } de la pièce "{ $part }" chevauche l’instance { $other_copy } de la pièce "{ $other_part }" (X{ $x0 } à { $x1 }, Y{ $y0 } à { $y1 }) : écartez-les

## Errors: inside the geometry library

# $what is toolpath-error-step or toolpath-error-medial-step.
toolpath-error-library-failed = { $what } a échoué dans la bibliothèque de géométrie
toolpath-error-step = { $step ->
    [pocket-offset] Le décalage de poche
    [joining-letters] La fusion des lettres
    [checking-joined-letters] La vérification des lettres fusionnées
    [material-left-union] L'union de la matière restante
    [material-left-offset] Le décalage de la matière restante
    [material-left-boolean] L'opération booléenne de la matière restante
    [comparing-shapes] La comparaison des formes
    [merging-islands] La fusion des îlots
    [subtracting-an-island] La soustraction d'un îlot
    [piece-outline] Le contour d'un morceau
    [piece-reach] La portée d'un morceau
   *[offset] Le décalage
}

toolpath-model-unreadable = le modèle { $id } ne peut pas être lu depuis le projet : { $error }
toolpath-relief-drill = l'outil { $tool } est un foret : un relief demande une fraise boule, une fraise droite ou une fraise en V
toolpath-relief-shape = la forme de l'outil { $tool } n'est pas connue : une fraise en V demande son angle, une fraise boule conique son angle et sa boule
toolpath-relief-no-area = un relief demande des formes fermées pour sa zone : le contour de son modèle, ou d'autres
toolpath-relief-gouge = la trajectoire du relief entamerait le modèle de { $depth } en ({ $x }, { $y }) ; rien n'est produit
toolpath-relief-past-board = la rampe de son bord dépasse le bord du panneau de { $by } et y est coupée ; un panneau plus grand, un bord plus étroit ou une rampe plus raide la garde entière
toolpath-relief-rim-narrow = le plat de son bord ({ $width }) est plus étroit que ce dont l'outil d'ébauche { $tool } a besoin ({ $need }, son diamètre et la surépaisseur des deux côtés) : autour du modèle, il s'arrête avant le fond et la finition enlève ce qu'il laisse ; un plat de { $need } lui permet de l'atteindre
toolpath-relief-ramp-gouge = la trajectoire du relief entamerait la rampe de son bord de { $depth } en ({ $x }, { $y }) ; rien n'est produit
toolpath-relief-roughing-tool = l'outil { $tool } ne peut pas ébaucher un relief : il faut une fraise droite ou une fraise hémisphérique simple
toolpath-relief-roughing-room = l'outil d'ébauche { $tool } n'a pas de place dans la zone du relief, limitée à la portée de la finition
toolpath-relief-deep = coupe { $depth } de profondeur avec le seul outil { $tool } ; une passe d'ébauche (op add-roughing) en enlève d'abord l'essentiel
toolpath-pieces-joint-too-small = des assemblages de { $size } sont trop petits pour l’outil de détourage : sa courbe la plus serrée demande un rayon de { $radius } (rayon de l’outil plus le jeu) ; faites des assemblages d’au moins { $least }, ou détourez avec un outil plus petit
toolpath-pieces-no-cut-out = un montage en morceaux demande un contournage extérieur qui détoure son contour : les morceaux sont ce contour coupé aux joints
toolpath-pieces-board-too-small = même { $max } × { $max } morceaux ne tiennent pas sur des planches de { $x } × { $y } : indiquez des planches plus grandes ou une grille
toolpath-pieces-no-seam = le joint { $seam } selon { $axis } est décalé, mais il n’y a que { $seams } joints dans ce sens
toolpath-pieces-seams-close = deux joints, ou un joint et le bord du contour, sont à moins de { $least } (trois tailles d’assemblage) : écartez les joints ou prenez moins de morceaux
toolpath-error-instances-overlap = { $part } : les instances { $other } et { $instance } se coupent ; écartez-les
