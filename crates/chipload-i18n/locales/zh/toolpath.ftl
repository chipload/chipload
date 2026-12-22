# Messages of the planner (crates/chipload-toolpath): rules a project must meet before it
# can be cut. Most are shown after the operation's label, as "Operation 3 (Outline): …";
# see job-operation-problem. Words in the texts that name fields or values of the project
# file (safe_z, z_zero, max_feed, entry: ramp, center_cutting, …) are written in the file
# that way and are never translated. A length or feed argument brings its own unit
# ("12.5 mm", "1200 mm/min").

## The project as a whole

toolpath-no-operations = 项目没有任何工序
toolpath-all-disabled = 所有工序都已停用：没有可加工的内容
# $tool is a tool's number.
toolpath-tool-undefined = 刀具 { $tool } 在项目中未定义
# Under the tool's spindle speed field.
toolpath-no-rpm-short = 未设主轴转速
toolpath-no-rpm = 刀具 { $tool } 未设主轴转速（rpm）
# Under the machine's safe height; $top is the height of the stock's top.
toolpath-safe-z-short = 必须高于毛坯顶面（Z { $top }）
# $zero is "top" or "bottom", as written in the project file.
toolpath-safe-z = safe_z { $safe } 必须高于毛坯顶面（Z { $top }）；z_zero 为 '{ $zero }'

## Depths and sizes

# $below is how far below the stock's bottom it goes, $allowed the setting "max depth
# below stock".
toolpath-too-deep = 终止深度 { $end } 低于毛坯（厚 { $thickness }）{ $below }，超过允许值 { $allowed }（毛坯下最大切深）
toolpath-clearance-radius = 超切量 { $clearance } 必须小于刀具半径 { $radius }
toolpath-finish-radius = 精修余量 { $stock } 必须小于刀具半径 { $radius }
toolpath-tab-height = 连接桥高度 { $height } 必须小于切深 { $cut }（终止深度减起始深度）
# $field is "feed" or "plunge_feed", as written in the project file.
toolpath-max-feed = { $field } { $feed } 超过机床最大进给 { $max }
toolpath-helix-for-path = 螺旋进刀仅用于挖槽；沿路径可以斜坡切入（entry: ramp）
toolpath-helix-for-chamfer = 螺旋进刀仅用于挖槽；倒角可垂直下刀或斜坡切入（entry: ramp）
toolpath-helix-radius = 螺旋半径 { $radius } 必须小于刀具半径 { $tool_radius }，否则中间会留下一根料芯
# $most is a number of tool diameters, $longest that as a length.
toolpath-lead-radius = 引入半径 { $radius } 超过 { $most } × 刀具直径（{ $longest }）

## Tools

# $tool is a tool's number, $type a kind of tool (job-tool-type).
toolpath-surface-endmill = 刀具 { $tool } 是{ $type }；表面铣需要立铣刀
toolpath-vcarve-vbit = V 型雕刻需要 V 刀，而刀具 { $tool } 是{ $type }
toolpath-chamfer-vbit = 倒角需要 V 刀，而刀具 { $tool } 是{ $type }
toolpath-vbit-no-angle = 刀具 { $tool } 是没有角度的 V 刀；请设置其角度
toolpath-pocket-endmill = 挖槽需要立铣刀，而刀具 { $tool } 是{ $type }
toolpath-path-drill = 刀具 { $tool } 是钻头，无法沿路径走刀；请使用立铣刀或 V 刀
toolpath-holes-vbit = 刀具 { $tool } 是 V 刀，无法加工孔；请使用钻头或立铣刀
# $method is the holes' method as written in the project file, "drill" or "bore"; $type
# a kind of tool with its article (job-tool-type-article).
toolpath-holes-method = 方式为{ $method ->
    [drill] drill（钻削），需要钻头
   *[bore] bore（镗削），需要立铣刀
}；而刀具 { $tool } 是{ $type }
# Angles in degrees.
toolpath-flank-not-centre-cutting = 刀具 { $tool } 不是中心切削刃，而连接桥侧边（{ $flank }°）比斜坡角度（{ $ramp }°）更陡；沿侧边下行即是斜坡，请把侧边角度调到不超过 { $ramp }°
toolpath-plunge-not-centre-cutting = 刀具 { $tool } 不是中心切削刃，而此工序垂直下刀；请改为斜坡切入（entry: ramp），或使用中心切削刀具
toolpath-ramp-too-short = 刀具 { $tool } 不是中心切削刃，斜坡只能在长度不小于刀具直径（{ $diameter }）的路径上进行；此路径长 { $length }：请使用中心切削刀具

## Rest machining

# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-tool = 残料精修跟在刀具 { $tool } 之后，但项目中没有这把刀
toolpath-rest-not-endmill = 残料精修跟在刀具 { $tool }（{ $type }）之后；挖槽的刀具应是立铣刀
# Two tool diameters.
toolpath-rest-not-larger = 跟随刀具 { $tool }（{ $large }）的残料精修需要一把比本挖槽刀具（{ $small }）更大的刀
toolpath-rest-dogbones = 狗骨让位与残料加工目前不能同时使用；请对大刀的挖槽设置狗骨
toolpath-rest-passes-dogbones = 狗骨让位与残料精修目前不能同时使用；带让位角的拐角不需要残料精修
toolpath-rest-pass-no-tool = 刀具 { $tool } 在项目中未定义
toolpath-rest-pass-endmill = 刀具 { $tool } 是{ $type }；残料精修用立铣刀加工
toolpath-rest-pass-larger = 刀具 { $tool }（{ $diameter }）必须小于其前面的刀具 { $before }（{ $before_diameter }）
toolpath-rest-pass-no-rpm = 刀具 { $tool } 未设主轴转速（rpm）
toolpath-floor-pass-endmill = 刀具 { $tool } 是{ $type }；槽底精修用立铣刀加工
toolpath-floor-no-fit = 轮廓 { $contours }：{ $diameter } 立铣刀放不进槽底；V 刀沿中心线清理

## Planning notes: warnings that don't stop the G-code

# A note about an operation after its label ("Operation 3 (Outline): …"); $note is one
# of the notes below.
toolpath-labelled = { $label }：{ $note }
# A note about one contour of an operation: "Operation 3 (Outline), contour #4: …".
toolpath-labelled-contour = { $label }，轮廓 #{ $contour }：{ $note }
# Lists built one item at a time: "1, 2, 3" and "1, 2 and 3". $list is the items so far.
toolpath-comma = { $list }、{ $item }
toolpath-and = { $list } 和 { $last }
# An operation's number in a list of operations.
toolpath-number = { $number }
# An operation's number and its kind in a list: "3 (pocket)".
toolpath-operation-kind = { $number }（{ $kind ->
    [profile] 轮廓
    [pocket] 挖槽
    [vcarve] V 型雕刻
    [path] 沿路径
    [chamfer] 倒角
    [flute] 凹槽
    [pattern] 填充
    [prism] 棱字
    [moulding] 线脚
    [holes] 钻孔
    [relief] 浮雕
   *[surface] 表面铣
}）
# $layers is the contour's layer names, $from and $to its two ends ("(10.000, 5.000) mm").
toolpath-skipped-open = 跳过 { $layers } 上的开放轮廓 #{ $contour }（{ $from } 至 { $to }）
toolpath-into-spoilboard = 切至毛坯下方 { $below }（切入垫板）
# A cut with Through ticked: deeper than the stock on purpose, said as a plain note.
toolpath-through-spoilboard = 切穿，深入垫板 { $below }
toolpath-through-corner = 只低于板材 { $below }，小于刀具圆角半径（{ $radius }）：圆角沿底边留下一条圆角料，可能夹住部件；请至少切低 { $radius }
toolpath-corner-ridges = 步距大于刀具平底宽度（{ $flat }）：槽底会留下高达 { $ridge } 的残料棱
# $operations lists operation numbers with their kind: "1 (pocket), 3 (profile) and 4 (holes)".
toolpath-plunge-unknown = 刀具 { $tool } 未标记 center_cutting，而{ $count ->
    [one] 工序 { $operations } 垂直下刀
   *[other] 工序 { $operations } 垂直下刀
}：请确认它是中心切削刀具，或改为斜坡切入（entry: ramp）
# $operations is a list of operation numbers ("1, 2 and 4"); $label the surface's label.
toolpath-surface-after = { $label } 在{ $count ->
    [one] 工序 { $operations } 
   *[other] 工序 { $operations } 
}切削毛坯之后才铣表面：表面铣通常应最先做
toolpath-surface-twice = { $label } 在工序 { $other } 之后再次铣整板：每个装夹通常铣一次板面即可
# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-earlier = 跟随刀具 { $tool } 的残料精修，但之前没有挖槽用该刀按同样深度加工这些图形；挖槽的余料将留在原地
toolpath-rest-pass-plunge = 用刀具 { $tool } 垂直下刀，而它未标记为中心切削；如非中心切削，请用螺旋或斜坡进刀
# $groups is how many separate runs of operations use the tool; $operations their numbers
# ("1, 2, 5").
toolpath-tool-returns = 刀具 { $tool } 在 { $groups } 组中使用（工序 { $operations }）；把它们排在一起可省一次换刀
toolpath-vbit-angle-unknown = 刀具 { $tool } 是没有角度的 V 刀：切削宽度未知，因此轮廓加工按其完整半径偏移，仿真按 90° 处理；请设置其角度
toolpath-vbit-no-tip = 刀具 { $tool } 未设刀尖直径；V 型雕刻将按尖刀处理
# Angles in degrees.
toolpath-flank-unknown-centre-cutting = 连接桥侧边（{ $flank }°）比斜坡角度（{ $ramp }°）更陡；刀具 { $tool } 未标记 center_cutting，请确认它是中心切削刀具

## Planning notes: profiles

# $loops is how many separate loops the contour is cut as.
toolpath-narrow-loops = 刀具放不进狭窄处；将分 { $loops } 圈分别加工，中间会留下余料
# $point is a start point the user set ("(10.000, 5.000) mm").
toolpath-start-far-contour = 起刀点 { $point } 距轮廓 #{ $contour } 有 { $distance }；将使用最近点
toolpath-start-twice-contour = 起刀点 { $point } 也落在轮廓 #{ $contour } 上，而它已有起刀点；此点被忽略
toolpath-tabs-inside = 内侧轮廓上的连接桥会夹住切下的芯料
# $contours is a list of contour numbers ("#3, #4").
toolpath-tabs-on-curves = 轮廓 { $contours } 上的部分连接桥落在拐角或曲线上（附近没有直线段）
# $pairs lists the tabs that meet, by number ("1 and 2, 3 and 4"); $flank is in degrees.
toolpath-tabs-joined = 连接桥 { $pairs } 在顶面以下相接（侧边 { $flank }°）：它们合并为一个较长的连接桥
toolpath-finish-lap-cuts = 精修圈在拐角或狭窄处最多切掉 { $most }（精修余量 { $stock }）
# A pocket's finishing pass (docs/specs/pocket-finish.md §5); $at is a point.
toolpath-pocket-finish-narrow = 挖槽在 { $at } 附近太窄，无法在留 { $wall } 侧壁余量的情况下粗加工：请调低侧壁余量，或换更小的刀具
toolpath-pocket-finish-roughing = 粗加工，侧壁留 { $wall }
# $style is the operation's corner style.
toolpath-corner-unreached = 拐角 { $point }：刀具无法伸入；{ $style ->
    [dogbone] 不设狗骨
   *[tbone] 不设 T 形让位
}

## Planning notes: pockets
## $contours is a list of contour numbers ("#3, #4"): the pocket's boundary and its islands.

toolpath-corners-not-rounded = 轮廓 { $contours }：环形刀路拐角未倒圆；倒圆会留下余料
toolpath-pocket-narrow = 轮廓 { $contours }：刀具放不进狭窄处；将分 { $areas } 个区域清料，中间留下余料
# $width is a number without its unit; $height brings the unit; $near is a point.
toolpath-uncut = 轮廓 { $contours }：{ $count } 处有未切削材料，最大者约 { $width } × { $height }，位于 { $near } 附近；请减小步距以清除
toolpath-lead-reduced = 轮廓 { $contours }：引入半径缩减为 { $used }（没有空间容纳 { $radius }）
toolpath-no-lead = 轮廓 { $contours }：没有空间做引入（连 { $least } 都不够）；侧壁不做引入直接切削
toolpath-helix-reduced = 轮廓 { $contours }：螺旋半径缩减为 { $used }（没有空间容纳 { $radius }）
toolpath-no-helix-room = 轮廓 { $contours }：没有空间做螺旋进刀（连 { $least } 都不够）；改为斜坡切入
toolpath-no-helix-narrow = 轮廓 { $contours }：没有空间做螺旋进刀（挖槽太窄）；改为斜坡切入
toolpath-no-helix-way = 轮廓 { $contours }：没有空间做螺旋进刀（其到达第一条刀路的路线经过侧壁或岛屿）；改为斜坡切入
toolpath-start-far-wall = 轮廓 { $contours }：起刀点 { $point } 距侧壁 { $distance }；将使用最近点
toolpath-start-twice-wall = 轮廓 { $contours }：起刀点 { $point } 落在已有起刀点的侧壁上；此点被忽略
toolpath-rest-nothing-left = 较大刀具已覆盖整个挖槽；没有余料可供残料加工
# $width is a number without its unit; $height brings the unit.
toolpath-rest-too-small = 残料加工：{ $count } 处余料对此刀具也太小（最大约 { $width } × { $height }）

## Planning notes: V-carving, follow paths and holes

# $across is the V-bit's diameter, $cap the deepest it carves, $wide the widest stroke it
# carves at that depth, $need the depth the widest stroke needs.
toolpath-vcarve-floor-left-bit = 轮廓 { $contours }：宽度超过 V 刀（{ $across }）最深只能切 { $cap } 的范围（表面处 { $wide }）：V 刀只切侧壁，槽底留在表面。请添加立铣刀槽底精修来清除
toolpath-vcarve-floor-left = 轮廓 { $contours }：宽度超过最深 { $cap } 雕刻范围（表面处 { $wide }）：V 刀只切侧壁，槽底留在表面。请添加立铣刀槽底精修来清除
toolpath-vcarve-floor-rings = 轮廓 { $contours }：V 刀按 { $step } 的间距环形清除立铣刀在槽底留下的残料，共切削 { $length }
toolpath-vcarve-floor-cleared = 轮廓 { $contours }：用 { $diameter } 立铣刀可清除 { $cleared } % 的槽底；不超过 { $largest } 的立铣刀即可全部清除
toolpath-vcarve-floor-cleared-none = 轮廓 { $contours }：用 { $diameter } 立铣刀可清除 { $cleared } % 的槽底；部分槽底对任何立铣刀都太窄
# $narrow is a length of centre line, $tip the V-bit's tip diameter.
toolpath-vcarve-narrow = 轮廓 { $contours }：{ $narrow } 的中心线窄于刀尖（{ $tip }），不会雕刻
toolpath-plug-too-deep = 镶件最深 { $deepest } 时才适合 V 刀 { $tool }，当前为 { $got }
toolpath-plug-copies = 镶件加工整块板材，其部件不能有实例
toolpath-plug-floor-wide = 槽底精修立铣刀（刀具 { $tool }）比 V 刀 { $bit } 宽：翻转镶件板材时会切到其边缘。请用更小的立铣刀
toolpath-plug-no-floor = 镶件没有槽底精修：槽壁之间的底板留在原地，镶件放不进去。请添加槽底精修
toolpath-plug-no-pocket = 镶件：在其他装夹中找不到它的挖槽（用 { $angle }° 刀对相同图形做的 V 雕）
toolpath-plug-wont-seat = 镶件：其挖槽深 { $pocket }，不深于镶件面（{ $face }）：镶件会在侧壁贴合前碰到槽底
toolpath-plug-pocket-kinks = 镶件：其挖槽忽略小于 { $degrees }° 的折角，两者在这些拐角处无法贴合
toolpath-plug-not-mirrored = 镶件：其部件未镜像，镶件将装反。请左右镜像该部件
toolpath-plug-gap = 镶件：胶层间隙 { $gap } 偏小（小于 { $least }）：镶件背面可能在侧壁贴合前碰到底板
toolpath-plug-thin-back = 镶件：通道下只剩 { $back } 板材（小于 { $least }）
toolpath-plug-flat-tip = 镶件：V 刀刀尖宽 { $tip }，镶件与挖槽在距直角 { $short } 内不会完全贴合；由胶水和加压填补
toolpath-inlay-pocket-no-floor = 镶嵌挖槽：没有槽底精修时，宽笔画的槽底留在表面，镶件放不进去。请添加槽底精修
toolpath-inlay-pocket-floor = 镶嵌挖槽：其槽底精修留有残余，低于表面最多 { $top }，高于镶件面（{ $face }）：镶件可能在侧壁贴合前搁在上面。请给槽底精修换更小的立铣刀
toolpath-plug-floor-left = 镶件：其槽底精修留有残余，低于表面最多 { $top }，高于其轮廓基准（{ $outline }）：翻面后会顶到底板。请给槽底精修换更小的立铣刀
toolpath-path-too-short = 轮廓 #{ $contour } 太短无法沿行（{ $length }）；已跳过
toolpath-groove-no-angle = 刀具 { $tool } 是没有角度的 V 刀：凹槽宽度未知
toolpath-groove-width = V 形槽顶部宽 { $width }
toolpath-flute-width = 凹槽顶部宽 { $width }
toolpath-flute-closed = 闭合轮廓 #{ $contour } 已跳过：凹槽沿开放图形加工（闭合凹槽用沿路径加工）
toolpath-flute-ramps-shortened = 轮廓 #{ $contour } 长 { $length }，短于其两个斜坡：斜坡按比例缩短
toolpath-pattern-overlap = 间距（{ $spacing }）窄于一条凹槽（{ $width }）：凹槽会互相重叠
toolpath-pattern-too-narrow = 轮廓 #{ $contour } 太窄放不下填充：该处不加工
toolpath-pattern-too-many = 凹槽数超过 { $most }：请加大间距
toolpath-pattern-width = 每条凹槽顶部宽 { $width }
toolpath-prism-flat-top = 轮廓 #{ $contour } 比刀具能起棱的宽度更宽：其边缘切至 { $deepest }，中间保持平坦
toolpath-prism-close = 轮廓 #{ $contour } 的沟槽触及轮廓 #{ $other }：该处边缘要多切 { $deeper }；请设置最大深度，或把图形拉开距离
toolpath-prism-vbit = 棱字需要 V 刀，而刀具 { $tool } 是{ $type }
toolpath-prism-deepest = 最深边缘为 { $depth }
toolpath-prism-below-stock = 最深边缘为 { $depth }，低于毛坯（{ $thickness }）：请设置最大深度，或用更大角度的 V 刀
toolpath-vcarve-below-stock = 雕刻深 { $depth }，低于毛坯（{ $thickness }）超过允许值 { $allowed }（毛坯下最大切深）：请减小终止深度
toolpath-vcarve-passes-over = 雕刻最深 { $depth }，其 { $count } 层分摊该深度
toolpath-moulding-no-width = 截面在路径横向没有宽度
toolpath-moulding-too-wide = 截面宽 { $width }：最大 { $most }
toolpath-moulding-profile-shape = 图形 S{ $shape } 不能作为截面：不存在或是闭合的（请画一个开放图形作为截面）
toolpath-moulding-stepover = 步距（{ $stepover }）大于刀具（{ $diameter }）
toolpath-moulding-bridge = 刀具够不到截面的全部（曲线比刀具更紧）：该处最多高出 { $gap }
toolpath-moulding-offset = 正在偏移线脚路径
toolpath-moulding-offset-near = 线脚路径的偏移在 ({ $x }, { $y }) 处离路径太近
toolpath-moulding-tool = 线脚需要球头刀或立铣刀，而刀具 { $tool } 是{ $type }
toolpath-moulding-below-stock = 截面切深 { $depth }，低于毛坯（{ $thickness }）
toolpath-moulding-deepest = 截面深 { $depth }，分 { $passes } 层
toolpath-path-past-cone = V 刀最深只能切到其锥面处（此处 { $deepest }），否则刀柄会摩擦；此路径深 { $depth }：请减小深度，或使用立铣刀
toolpath-chamfer-past-cone = 刀具 { $tool } 最多切出宽 { $widest } 的倒角，否则刀柄会摩擦；此倒角宽 { $width }：请减小宽度，或使用更大角度的 V 刀
toolpath-holes-not-circles = 已跳过 { $count } 个不是圆的图形
# $diameter is the holes' diameter, $tool the tool's, $within how far they may differ.
toolpath-holes-not-drill-size = { $count } 个 { $diameter } 的孔：不是 { $tool } 钻头的尺寸（偏差须在 { $within } 内）；不加工
toolpath-holes-too-small-to-bore = { $count } 个 { $diameter } 的孔：对 { $tool } 刀具来说太小无法镗削（可镗 { $smallest } 及以上）；不加工
toolpath-holes-core = { $count } 个孔会留下松动的料芯（孔径超过两倍刀具）：请压住它，或改用挖槽

## Errors: why no toolpath could be made

toolpath-error-cancelled = 已取消生成
# An error after where it happened: $context is an operation's label, or one of the
# context texts below.
toolpath-error-context = { $context }：{ $error }
toolpath-error-label-contour = { $label }，轮廓 #{ $contour }
# $part is a part's name, $copy the instance's number.
toolpath-error-part-copy = 部件 { $part }，实例 { $copy }
toolpath-error-copy = 实例 { $copy }
# $at is an operation's number in the cut list ("3", "3.1" for a rest pass).
toolpath-error-no-operation = 项目中没有工序 { $at }

## Errors: selecting shapes

# $shapes are shape numbers ("S4, S7").
toolpath-error-shape-missing = 图形 { $shapes } 不属于任何轮廓（已删除，或是导入时移除的重复或零长线段）
toolpath-error-construction = { $shapes } 是构造几何：永不加工。请改为普通图形，或选择其他图形
# $layers are layer names, separated by commas.
toolpath-error-partly-selected = 轮廓 #{ $contour } 只有部分被选中（图层 { $layers }）；请修正图纸或选择器
# $reason is why the drawing's contour can't be machined, as the DXF import found it (in English).
toolpath-error-contour-invalid = 轮廓 #{ $contour } 无效：{ $reason }
# $selector is what the operation selects, built from the toolpath-error-selector texts.
toolpath-error-selects-nothing = 选择器 { $selector } 没有匹配到任何内容
# $contours are contour numbers ("#3, #4").
toolpath-error-selects-open = 选择器 { $selector } 只匹配到开放轮廓（{ $contours }）；此工序需要闭合轮廓；沿路径可加工开放图形，单线字体文字也可以
toolpath-error-selector-layer = 图层 '{ $layer }'
toolpath-error-selector-shapes = 图形 { $shapes }
toolpath-error-selector-and = { $first } 和 { $second }
# $id is the number of a DXF, a picture or a text in the project.
toolpath-error-selector-dxf = DXF { $id }
toolpath-error-selector-image = 图像 { $id }
toolpath-error-selector-text = 文字 { $id }
toolpath-error-selector-model = 模型 { $id }
# $shapes are the shapes left out ("S3, S5").
toolpath-error-selector-but = { $source }，但排除 { $shapes }
toolpath-error-selector-of = { $source } 的 { $what }
# $a and $b are contour numbers.
toolpath-error-same-shape = 轮廓 #{ $a } 和 #{ $b } 是同一个图形；请只选其一

## Errors: operations and tools

toolpath-error-pass-depths = 深度须满足 0 <= 起始（{ $start }）< 终止（{ $end }），且每层切深（{ $step_down }）须为正
# $tool is a tool's number.
toolpath-error-rest-tool = 残料精修跟在刀具 { $tool } 之后，但项目中没有这把刀
# $diameter is the hole's, $tool the tool's diameter.
toolpath-error-blind-bore = 孔 { $diameter } 为盲孔且超过 { $tool } 刀具的两倍；请改用挖槽
# $tool is the tool's number, $type its kind as written in the project file (endmill, drill, vbit).
toolpath-error-no-hole-fits = 所选圆没有一个能用刀具 { $tool }（{ $diameter } { $type }）加工
toolpath-error-no-hole-drill-size = 所选圆没有一个能用刀具 { $tool }（{ $diameter } { $type }）加工：钻头只加工与自己尺寸相同的圆（偏差须在 { $within } 内），而{ $count ->
    [one] 该圆为 { $least }
   *[other] 这些圆在 { $least } 到 { $most } 之间
}
toolpath-error-no-hole-to-bore = 所选圆没有一个能用刀具 { $tool }（{ $diameter } { $type }）加工：它只能镗 { $smallest } 及以上的孔，而{ $count ->
    [one] 该圆为 { $least }
   *[other] 这些圆在 { $least } 到 { $most } 之间
}
toolpath-holes-deep-no-pecks = 一次钻深 { $depth }，超过钻头直径 3 倍：切屑可能堵塞、钻头咬死；请分层啄钻（一个直径 { $peck } 是常用起点）
toolpath-error-no-depth = 没有可加工到的深度
toolpath-error-no-angle = 刀具 { $tool } 没有角度
# $got is an angle in degrees, without its unit.
toolpath-error-vbit-angle = V 刀角度必须大于 0 且小于 180 度，当前为 { $got }
# $got is a length, without its unit.
toolpath-error-stepover = 步距必须为正，当前为 { $got }

## Errors: profiles, ramps and tabs

toolpath-error-ring-no-length = 轮廓加工的环没有长度
toolpath-error-lap-no-course = 侧壁圈没有行进路线
# $angle is in degrees, without its unit; $length is how far the ring goes around.
toolpath-error-ring-ramp = 环太短，无法以 { $angle }° 斜坡下降 { $drop }（环周长 { $length }）；请用更陡的斜坡角度，或用中心切削刀具垂直下刀
# $reach is how much of the path the ramp may use.
toolpath-error-ramp-reach = 路径太短，无法以 { $angle }° 斜坡下降 { $drop }（只有 { $reach } 可用于斜坡）；请用更陡的斜坡角度，或用中心切削刀具垂直下刀
toolpath-error-path-ramp = 路径太短，无法以 { $angle }° 斜坡下降 { $drop }（长 { $length }）；请用更陡的斜坡角度，或用中心切削刀具垂直下刀
# $angle is in degrees, without its unit.
toolpath-error-helix-turns = 半径 { $radius }、角度 { $angle }° 的螺旋需要 { $turns } 圈才能下降 { $drop }；请加大半径或用更陡的角度
# $offset is how far inside the line the tool's centre would run.
toolpath-error-tool-does-not-fit = 刀具放不进轮廓内部（其中心将落在离线 { $offset } 处）
toolpath-error-offset-verification = 偏移校验失败（路径与轮廓的距离不是刀具半径）；轮廓可能有缺陷
# $farthest is how far the finishing lap runs from the roughing path.
toolpath-error-roughing-reach = 粗加工够不到部分侧壁（精修圈距粗加工路径 { $farthest }，超过一个刀具半径）：请减小精修余量或换更小的刀具
# $fits is how many tabs would fit.
toolpath-error-tabs-fit = { $count } 个宽 { $width } 的连接桥放不进长 { $length } 的路径（{ $fits ->
    [0] 一个都放不下
   *[other] 最多容纳 { $fits } 个
}）
toolpath-tab-on-start = { $at } 处的连接桥覆盖了环形刀路起点，或距起点不足半个刀具直径——每层都要在那里下刀；请移动连接桥或环形起点
toolpath-tabs-too-close = { $at } 和 { $other } 处的连接桥太近：两中心之间需要连接桥宽度加两个刀具直径
toolpath-tab-no-ring = { $label }：放在 { $at } 的连接桥已不在其任何轮廓上（图纸是否改过？）；请移动或移除它
# $from is a distance along the ring without its unit, $to one with it.
toolpath-error-tab-carry = 无法把一个连接桥（沿环 { $from } 至 { $to }）搬移到粗加工环上
# $what is one of the three texts after it.
toolpath-error-tab-verification = 连接桥刀路校验失败：{ $what }
# $z is a height, $at a distance along the ring.
toolpath-error-tab-below = 沿环 { $at } 处的 Z{ $z } 低于连接桥
toolpath-error-tab-back = 刀具在 { $at } 处沿环折返
toolpath-error-tab-end-below = 连接桥末端沿环 { $end } 处的 Z{ $z } 低于连接桥顶面 Z{ $top }
# $label is the operation's label; $at the corner's point.
toolpath-error-corner-leg = { $label }：拐角 { $at } 处的让位腿没有按进出往返的方式进入环形刀路
toolpath-corner-cuts = { $label }：拐角 { $at } 处的{ $style ->
    [dogbone] 狗骨
   *[tbone] T 形
}让位同时切进了轮廓 #{ $contour }：请检查该处部件，或为此拐角换一种让位方式
toolpath-corner-cuts-own = { $label }：拐角 { $at } 处的{ $style ->
    [dogbone] 狗骨
   *[tbone] T 形
}让位同时切进其轮廓 #{ $contour } 的另一条边：请检查该处部件，或为此拐角换一种让位方式（换贴另一条边的 T 形，或改圆角）
toolpath-corner-choice-unmatched = { $label }：在 { $at } 单独设置的拐角已不是其图形的拐角（图纸是否改过？）；请移除设置或重新设置
# $x and $y are a point's coordinates, without their unit.
toolpath-error-arc-off-circle = 圆弧输出：({ $x }, { $y }) 不在其标记的圆上

## Errors: pockets

# $contours are contour numbers ("#3, #4"): the pocket's boundary and its islands.
toolpath-error-islands-enclose = 轮廓 { $contours }：重叠的岛屿在它们之间围出了一个区域，挖槽尚不支持
toolpath-error-pocket-no-fit = 轮廓 { $contours }：刀具（直径 { $diameter }）放不进挖槽
toolpath-error-pocket-no-fit-clearance = 轮廓 { $contours }：刀具（直径 { $diameter }，超切 { $clearance }）放不进挖槽
toolpath-error-not-nested = 轮廓 { $contours }：挖槽偏移没有嵌套
toolpath-error-too-many-rings = 轮廓 { $contours }：挖槽环数超过 { $most }
toolpath-error-pocket-verification = 轮廓 { $contours }：挖槽刀路校验失败（离侧壁或岛屿太近）；图纸可能有缺陷
toolpath-error-nothing-to-clear = 无可清料：所选岛屿覆盖了所选边界（轮廓 { $contours }）
toolpath-error-island-outside = 挖槽偏移产生了一个所有区域之外的岛屿
toolpath-error-shrink-hole = 挖槽偏移在收缩单个环时产生了一个孔
toolpath-error-open-loop = 挖槽偏移在应为闭合环处返回了开放环
toolpath-error-rest-outside = 残料加工区域位于挖槽之外
toolpath-error-left-hole-outside = 余料区域：有一个孔位于所有拼块之外
toolpath-error-left-holes-enclose = 余料区域：孔围出了一个区域
toolpath-error-left-wrong-area = 余料区域：一次布尔运算给出了错误区域
toolpath-error-left-invalid = 余料区域：偏移库返回了无效几何

## Errors: V-carving, centre lines and letters

# What a centre line is for, inside the texts below.
toolpath-error-medial-name = { $name ->
    [vcarve] V 型雕刻
   *[centre-line] 中心线
}
# $name is toolpath-error-medial-name; $error the Voronoi library's own words.
toolpath-error-medial-failed = 轮廓 { $contours }：{ $name }中心线无法生成（{ $error }）；轮廓是否有接触或自交？
toolpath-error-medial-cell = { $name }中心线：一个单元缺少其弦
# $reach is how far from the origin the centre line works.
toolpath-error-medial-far = { $name }轮廓在 { $at } 距图纸原点太远（中心线适用范围为 ±{ $reach }）
toolpath-error-medial-step = { $name }中心线
toolpath-error-vcarve-verification = 轮廓 { $contours }：V 雕校验失败：切削将在 { $at } 附近越过轮廓
toolpath-error-join-gave = 合并两条重叠轮廓得到 { $outlines } 条轮廓
toolpath-error-join-changed = 合并重叠轮廓改变了 { $at } 附近的填充区域
toolpath-error-joined-cross = 合并后的轮廓互相交叉
toolpath-error-outline-unreadable = 一条几何库无法读取的轮廓

## Errors: instances and parts

# $width is the cut's width; $got the pitch, without its unit.
# $copy and $other_copy are instances' numbers; the X and Y numbers are without their unit.
# $part and $other_part are parts' names; $x0 and $y0 are without their unit.
toolpath-error-parts-overlap = 部件“{ $part }”实例 { $copy } 与部件“{ $other_part }”实例 { $other_copy } 重叠（X{ $x0 } 至 { $x1 }，Y{ $y0 } 至 { $y1 }）：请把它们分开

## Errors: inside the geometry library

# $what is toolpath-error-step or toolpath-error-medial-step.
toolpath-error-library-failed = { $what }在几何库内部失败
toolpath-error-step = { $step ->
    [pocket-offset] 挖槽偏移
    [joining-letters] 合并字形
    [checking-joined-letters] 检查合并后的字形
    [material-left-union] 余料并集
    [material-left-offset] 余料偏移
    [material-left-boolean] 余料布尔运算
    [comparing-shapes] 比较图形
    [merging-islands] 合并岛屿
    [subtracting-an-island] 减去岛屿
    [piece-outline] 拼块轮廓
    [piece-reach] 拼块范围
   *[offset] 偏移
}

## Reliefs (docs/specs/stl-relief.md)
# $error is the base64 decoder's words.
toolpath-model-unreadable = 无法从项目中读取模型 { $id }：{ $error }
toolpath-relief-drill = 刀具 { $tool } 是钻头：浮雕需要球头刀、立铣刀或 V 刀
toolpath-relief-shape = 刀具 { $tool } 的形状未知：V 刀需要角度，锥形球头刀需要角度和球径
toolpath-relief-no-area = 浮雕需要闭合图形确定范围：其模型的轮廓，或其他图形
# $depth is how far the path cut into the model, at ($x, $y).
toolpath-relief-gouge = 浮雕路径会在 ({ $x }, { $y }) 处切入模型 { $depth }；不生成任何内容
toolpath-relief-past-board = 其边框斜坡超出板材边缘 { $by }，超出部分被切掉；加大板材、缩小边框或用更陡的斜坡可保全它
toolpath-relief-rim-narrow = 其边框平面 { $width } 窄于粗加工刀具 { $tool } 所需（{ $need }，其直径加两侧余量）：绕模型加工时它到不了槽底，剩余由精修完成；平面取 { $need } 可使其到达
toolpath-relief-ramp-gouge = 浮雕路径会在 ({ $x }, { $y }) 处切入其边框斜坡 { $depth }；不生成任何内容
toolpath-relief-roughing-tool = 刀具 { $tool } 无法对浮雕粗加工：需要立铣刀或普通球头刀
toolpath-relief-roughing-room = 粗加工刀具 { $tool } 在浮雕范围内没有容身空间（须保持在精修可达范围内）
toolpath-relief-deep = 仅用刀具 { $tool } 切深 { $depth }；一道粗加工（add-roughing）可先去除大部分
toolpath-pieces-joint-too-small = { $size } 的接缝对切除刀具太小：其最紧曲线需要半径 { $radius }（刀具半径加超切量）；请把接缝至少加大到 { $least }，或用更小的刀具切除
toolpath-pieces-no-cut-out = 拼块装夹需要一道切出其轮廓的外轮廓工序：拼块正是该轮廓沿接缝切出的结果
toolpath-pieces-board-too-small = 连 { $max } × { $max } 的拼块都放不进 { $x } × { $y } 的板材：请用更大的板材或改网格
toolpath-pieces-no-seam = 沿 { $axis } 的接缝 { $seam } 被偏移，但该方向只有 { $seams } 条接缝
toolpath-pieces-seams-close = 两条接缝之间，或接缝与轮廓边缘之间距离小于 { $least }（三个接缝尺寸）：请拉开接缝或减少拼块数
toolpath-error-instances-overlap = { $part }：实例 { $other } 和 { $instance } 相互切入；请把它们分开
