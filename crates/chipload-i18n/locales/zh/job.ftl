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
job-problem-at = { $path }：{ $problem }
# A problem of an operation after its label ("Operation 3 (Outline): …").
job-operation-problem = { $label }：{ $problem }
# A shape's problem: $at is its place (drawing.shapes.4), $id its number (S7), $problem
# the problem with its field ("radius: must be …").
job-shape-problem = { $at }（S{ $id }）：{ $problem }
# Operations by their number, and with the name the user gave them.
job-operation-label = 工序 { $number }
job-operation-label-named = 工序 { $number }（{ $name }）
# A rest pass of a pocket: $number is the pocket's and the pass's, as "3.1".
job-operation-label-rest = 工序 { $number }（残料）
job-operation-label-named-rest = 工序 { $number }（{ $name }，残料）
job-operation-label-floor = 工序 { $number }（槽底）
job-operation-label-named-floor = 工序 { $number }（{ $name }，槽底）
job-operation-label-roughing = 工序 { $number }（粗加工）
job-operation-label-named-roughing = 工序 { $number }（{ $name }，粗加工）
job-operation-label-smoothing = 工序 { $number }（平滑）
job-operation-label-named-smoothing = 工序 { $number }（{ $name }，平滑）
# The kinds of tools, alone and with their article, inside other messages.
job-tool-type = { $type ->
    [drill] 钻头
    [ballnose] 球头刀
    [vbit] V 刀
   *[endmill] 立铣刀
}
job-tool-type-article = { $type ->
    [drill] 一把钻头
    [ballnose] 一把球头刀
    [vbit] 一把 V 刀
   *[endmill] 一把立铣刀
}

## Rules for any value

job-must-be-positive = 必须大于 0，当前为 { $got }
job-must-be-positive-number = 必须为正数，当前为 { $got }
job-vcarve-passes = 必须为 1 到 { $most } 的整数，当前为 { $got }
job-vcarve-step-down = 必须至少为 { $least }，使层数不超过 { $most }，当前为 { $got }
job-vcarve-ignore-kinks = 必须在 0 到 { $most } 度之间，当前为 { $got }
job-vcarve-plug-start = 必须大于起始深度（{ $start }）且小于终止深度（{ $end }），当前为 { $got }
job-vcarve-plug-kinks = 镶件必须为 0，以便在每个拐角贴合其挖槽，当前为 { $got }
job-must-be-more-than-0 = 必须大于 0，当前为 { $got }
job-must-be-0-or-more = 必须不小于 0，当前为 { $got }
job-pattern-between = 两组线的夹角必须大于 0° 且不超过 90°，当前为 { $got }°
job-through-stale = 切穿毛坯，因此终止于 { $depth }
job-stock-fit-needs-centred = 适配图纸的毛坯必须居中于图纸（stock.origin: drawing）
job-must-be-1-or-more = 必须为 1 或更多
job-must-be-at-least-1 = 必须至少为 1
job-must-not-be-empty = 不能为空
job-must-be-finite = 必须为有限数值
# $got is an angle in radians, without a unit.
job-must-be-finite-got = 必须为有限数值，当前为 { $got }
# $got is a value that isn't a number (NaN, inf).
job-must-be-number = 必须是数字，当前为 { $got }
# Two lengths without their unit.
job-must-be-numbers = 必须是数字，当前为 ({ $x }, { $y })
job-xy-must-be-numbers = x 和 y 必须是数字，当前为 ({ $x }, { $y })
# $id is a number given to two things of the same kind.
job-id-twice = { $id } 被使用了两次
job-frame-shape-twice = 图形 { $id } 属于两个边框
# Unitless numbers.
job-more-than-0-at-most = 必须大于 0 且不超过 { $most }，当前为 { $got }
job-path-blend-range = 必须在 0 到 { $most } 之间，当前为 { $got }
job-rotation-range = 必须不小于 0 且小于 360 度，当前为 { $got }
job-angle-below-180 = 必须大于 0 且小于 180 度，当前为 { $got } 度
job-ramp-angle-range = 必须大于 0 且不超过 30 度，当前为 { $got } 度
job-flank-angle-range = 必须大于 0 且不超过 90 度，当前为 { $got } 度

## Instances and grids of them

job-copies-per-side = 必须在 1 到 { $most } 之间，当前为 { $got }
job-copies-too-many = 实例总数最多 { $most } 个，当前为 { $got }
job-copies-pitch-zero = 该方向多于一个副本时间距不能为 0

## Pictures and texts

# A picture setting's range in pixels; numbers without unit.
job-image-range-px = 必须为 { $low } 到 { $high } px，当前为 { $got } px
# A picture setting's range as an area in square millimetres; numbers without unit.
job-image-range-area = 必须为 { $low } 到 { $high } mm²，当前为 { $got } mm²
# A length's range: $low is a number alone, $high and $got have their unit.
job-image-range-length = 必须在 { $low } 到 { $high } 之间，当前为 { $got }
# "auto" is written in the project file as it is.
job-image-threshold = 必须为 1 到 254 或 "auto"，当前为 { $got }
job-image-missing = 图片缺失
job-model-missing = 模型文件缺失
job-model-keep = 必须大于 0 且不超过 1（从模型顶面保留的比例），当前为 { $got }
job-model-picture-up = 图片模型从上方查看：up 必须是 z
job-model-picture-range = 必须在 { $low } 到 { $high } 之间，当前为 { $got }
job-text-empty = 为空：请输入要加工的内容
job-text-height = 必须大于 0 且不超过 { $most }，当前为 { $got }
# $heights is a number of text heights, $most that as a length.
job-text-spacing = 两个方向的字距都不得超过 { $heights } 倍字高（{ $most }），当前为 { $got }
job-text-along-and-arc = 同时设置了沿图形和沿圆弧：请只保留其一
job-text-along-no-shape = 不存在可沿其排布的绘制图形 { $id }

## The drawing

# next_shape_id is a field of the project file.
job-shape-id-range = 必须在 1 到 next_shape_id - 1（{ $most }）之间，当前为 { $got }
# drawing.images, drawing.dxfs and drawing.texts are places in the project file; $id is
# a number.
job-no-image = drawing.images 中没有图像 { $id }
job-image-untraced = 图片 { $id } 是背景底图，没有图形
job-no-model = drawing.models 中没有模型 { $id }
job-relief-stepover = 不得超过刀具直径的 { $most }，当前为 { $got }
job-relief-allowance = 必须不小于 0，当前为 { $got }
job-relief-smoothing-alone = 平滑工序一次性沿表面走刀，因此需要先有浮雕的粗加工：请添加或启用粗加工，或关闭平滑
job-relief-ramp = 必须在 { $least }° 到 90° 之间，当前为 { $got }°
job-relief-rim-corner = 必须在 0 到边框宽度（{ $width }）之间，当前为 { $got }
job-relief-rim-hull = 必须在 0（轮廓原样）到 1（其凸包）之间，当前为 { $got }
job-no-dxf = drawing.dxfs 中没有 DXF { $id }
job-no-text = drawing.texts 中没有文字 { $id }
job-no-group = drawing.groups 中没有组合 { $id }
job-group-empty = 一个组合至少要包含一个图形或文字
job-group-not-drawn = 图形 { $shape } 不是绘制图形：只有绘制的图形和文字可以组合
job-group-shape-twice = 图形 { $shape } 已在两个组合中
job-group-text-twice = 文字 { $text } 已在两个组合中
job-shape-one-source = 一个图形只能来自一个图像、DXF 或文字
job-path-no-segments = 一个图形至少需要一个线段
job-segment-not-finite = 坐标必须为有限数值，半径必须为正
job-corner-radius-tiny = 尖角请设 0，否则至少为 { $least }，当前为 { $got }
job-corner-radius-too-large = 最多 { $most }（短边的一半），当前为 { $got }
# $closed is "closed" or "open".
job-polyline-points = { $closed ->
    [closed] 闭合
   *[open] 开放
}折线至少需要 { $least } 个点，当前为 { $got }
# $tolerance is a length.
job-point-on-previous = 与上一个点重合（距离小于 { $tolerance }）
job-bulges-count = 每段一个鼓凸值，本折线需要 { $wanted } 个，当前为 { $got }
job-bulge-range = 必须在 -1 到 1 之间（最多半圆），当前为 { $got }

## Machine and tools

# Two lengths without their unit.
job-work-zero-not-finite = x 和 y 必须为有限数值，当前为 { $x }、{ $y }
job-tip-diameter = 必须不小于 0 且小于直径（{ $diameter }），当前为 { $got }
job-tapered-ball-needs-tip = 锥形球头刀需要刀尖球径（tip_diameter）
job-tool-corner-radius-too-large = 必须小于直径（{ $diameter }）的一半，当前为 { $got }：圆角达到直径一半的刀具就是球头刀，请在类型中选择“球头刀”
job-tool-corner-radius-endmill-only = 只有立铣刀才有圆角半径

## Parts

job-no-parts = 项目至少需要一个部件
job-no-setups = 项目没有装夹；至少需要一个
job-setup-twice = 装夹 id { $id } 被使用了两次
job-no-such-setup = setups 中没有装夹 { $id }
job-back-of-itself = 装夹不能以自己为背面
job-back-of-a-back = 装夹 { $id } 本身就是背面：背面不能再翻面
job-two-backs = 装夹 { $id } 有两个背面：一块板材只有一个背面
job-dowels-no-back = 销孔是为带背面的板材正面加工的，而装夹 { $id } 没有背面
job-pieces-spacing = 拼块接缝尺寸至少要相差两倍：至少 { $size }
job-pieces-shifts = 有 { $count } 个接缝偏移，但网格在该处只有 { $seams } 条接缝
job-pieces-two-sided = 拼块装夹目前不能是双面的
job-pieces-copies = 拼块装夹目前不能有实例，而“{ $part }”有实例
job-pieces-placed = 拼块装夹目前不能把部件放在绘制位置之外，而“{ $part }”被移动了
job-dowels-not-through = 销孔要切穿板材进入垫板：请把“毛坯下最大切深”设为销钉深度
job-dowel-not-circle = 图形 { $shape } 不是绘制的圆：销孔必须是一个圆
job-dowel-off-axis = 销孔 { $shape } 偏离板材翻转轴线 { $off }，翻面后将无法对上销钉
job-part-twice = 部件 { $id } 被列出了两次
job-part-name-taken = 另一个部件已命名为“{ $name }”
# "parts" is a place in the project file.
job-no-part = parts 中没有部件 { $id }
job-part-order = 部件 { $part } 的工序必须全部排在部件 { $before } 的工序之前

## Placement and depths

job-scale-range = 必须在 { $low } 到 { $high } 之间，当前为 { $got }
# end_depth is a field of the project file.
job-start-below-end = 必须小于 end_depth（{ $end }），当前为 { $got }
job-on-line-clearance = 沿线加工的轮廓没有可超切的侧向；必须为 0，当前为 { $got }

## Surfacing

# Fractions of the tool diameter.
job-surface-stepover = 必须为刀具直径的 { $low } 到 { $high }，当前为 { $got }
job-surface-too-deep = 表面铣不能低于毛坯底面（厚度 { $thickness }），当前为 { $got }

## Which shapes an operation cuts

job-selector-empty = 选择器需要一个 DXF、图像、文字、图层或图形
job-exclude-no-source = 只能从整个 DXF、图像或文字中排除图形
# $source is "dxf", "image" or "text"; $id its number.
job-exclude-missing = 图形 { $shape } 已不在{ $source ->
    [dxf] DXF
    [image] 图像
    [group] 组合
   *[text] 文字
} { $id } 中：请重新选择要排除的图形
job-selector-one-source = 一个选择器只能指定一个 DXF、图像或文字
# The part in braces is written in the project file as it is; $text is a number.
job-select-letter = 图形 { $shape } 是文字的一个字形，每次重建文字都会变化：请改为选择文字（{"{"}"text": { $text }{"}" }）
job-select-traced = 图形 { $shape } 描摹自图片，每次重新描摹都会变化：请改为选择图片（{"{"}"image": { $image }{"}" }）
job-select-centre-lines = 图像 { $image } 描摹为开放中心线：请用沿路径加工它们，或把图像改描摹为轮廓

## Operations

job-on-line-corners = 沿线加工的轮廓没有需要清根的内角
job-tbone-wall = T 形让位需要其贴靠的边：请选择较长边或较短边
job-wall-only-tbone = 只有 T 形让位才需要贴靠边
job-corner-chosen-twice = { $at } 处的拐角被设置了两次
job-starts-not-finite = 每个起刀点都需要有限的 x 和 y
job-stepover-at-most-1 = 必须不超过 1（刀具直径的比例），当前为 { $got }
job-on-line-finish = 沿线加工的轮廓没有可精修的侧壁；请选择内侧或外侧
# Lengths without their unit.
job-skin-above-step-down = 必须不超过每层切深（{ $step_down }），当前为 { $got }
job-skin-above-cut = 必须小于切深（{ $cut }，终止深度减起始深度），当前为 { $got }
job-skin-above-tabs = 必须小于连接桥高度（{ $height }），当前为 { $got }
# A pocket's finishing pass (docs/specs/pocket-finish.md).
job-pocket-finish-negative = 必须不小于 0，当前为 { $got }
job-pocket-finish-zero = 没有留下可精修的部分：请给侧壁或槽底设置余量
job-pocket-finish-through = 切穿的挖槽没有槽底可精修：请把槽底余量设为 0
job-pocket-finish-rest = 残料挖槽本身就是轻度清修，不能再带精修

## Lists

# Messages joined: "a; b; c" and "a, b, c".
job-semicolons = { $list }；{ $last }
job-commas = { $list }、{ $last }

## Project files that can't be read

# $found is the schema_version in the file, as written there ("missing" when there is none).
job-error-version = 项目的 schema_version { $found } 不受支持：本版本的 Chipload 读取 { $oldest } 到 { $current }。请更新 Chipload 或检查文件。
job-error-too-old = 项目的 schema_version { $found } 早于项目格式，已无法读取。请用 Chipload 0.3.0 打开并保存，或重新导入其 DXF。
# $reason is why the old file can't be carried forward, in English: it names the file's fields.
job-error-cannot-migrate = 此项目（schema_version { $from }）无法打开：{ $reason }
# $reason is the operating system's or JSON reader's own words, or one of the job-error texts below.
job-error-unreadable = 无法读取项目文件 { $path }：{ $reason }
# $reason is the JSON reader's own words, or the project's problems joined by semicolons.
job-error-invalid = 项目文件 { $path } 无效：{ $reason }
job-error-not-object = 必须包含一个 JSON 对象
# $error is the operating system's words.
job-error-cannot-write = 无法写入：{ $error }
job-error-no-backup = 无法把旧版本保留为 .bak：{ $error }
# On the command line, after `set`: $paths are the values set, as paths in the project file.
job-set-would-not-load = 设置 { $paths } 后项目无法加载：{ $reason }
# On the command line, after `set`: $path is a back setup's stock or work zero; $back and $front are setup names; $instead the front's path.
job-set-back-follows-front = 无法设置 { $path }：{ $back } 是 { $front } 的翻面，与其共用板材和工件零点。请改为设置 { $instead }。
job-path-moved = { $path } 已不在项目中：自格式 41 起，部件的放置位置保存在其装夹中。请使用 { $instead }。

## The tool library and machine profiles

# $path is the library, settings or recovery file; $found its schema_version as written there.
job-library-error-version = { $path }：schema_version { $found } 不受支持：本版本的 Chipload 读取 { $current }。请更新 Chipload 或检查文件。
# $reason is the operating system's or JSON reader's own words, or a job- text.
job-library-error-unreadable = 无法读取 { $path }：{ $reason }
# $reason is the JSON reader's own words, or the file's rule violations (in English).
job-library-error-invalid = { $path } 无效：{ $reason }
job-library-error-unwritable = 无法写入 { $path }：{ $reason }
# A change the library refuses: $reason is one of the texts below, or the app's own words.
job-library-error-refused = { $reason }
job-library-no-tool = 没有名为“{ $name }”的刀具
job-library-no-machine = 没有名为“{ $name }”的机床
job-library-no-material = 没有名为“{ $name }”的材料
job-library-material-exists = 已存在名为“{ $name }”的材料
# $entry is "tool" or "machine".
job-library-no-entry = 没有名为“{ $name }”的{ $entry ->
    [machine] 机床
   *[tool] 刀具
}
# A file to import that holds the other library: $path is the file, $hint one of the two texts after it.
job-library-other-file = { $path }：{ $hint }
job-library-holds-machines = 此文件保存的是机床档案而非刀具：请按“机床”导入
job-library-holds-tools = 此文件保存的是刀具而非机床档案：请按“刀具”导入
# A value that differs between a project and the library, or a library and a file:
# "diameter 6 mm -> 8 mm". $what is job-library-field; $from and $to its values. Values
# that are words of the project file (endmill, vbit, cw, ccw, files, program, mm, inch,
# bottom-left, …) and names are written as they are.
job-library-change = { $what } { $from } -> { $to }
job-library-field = { $field ->
    [type] 类型
    [diameter] 直径
    [flutes] 刃数
    [centre-cutting] 中心切削
    [rpm] 转速
    [angle] 角度
    [tip] 刀尖
    [corner-radius] 圆角半径
    [id] 编号
    [cutting-values] 切削参数
    [post] 后处理器
    [G-code-units] G 代码单位
    [tool-changes] 换刀方式
    [safe-Z] 安全高度 Z
    [spindle] 主轴
    [max-feed] 最大进给
    [path-blend] 路径圆滑
    [travel] 行程
    [work-zero] 工件零点
    [max-overcut] 毛坯下最大切深
    [tool-values] 一把刀具的参数
    [style-tool] 刀具
    [style-settings] 工序
   *[other] { $field }
}
# An angle in degrees, $degrees without its unit.
job-library-degrees = { $degrees }°
# No value.
job-library-none = 无
job-library-yes-no = { $value ->
    [yes] 是
    [no] 否
   *[unknown] 未知
}
# The travel of a machine: $x and $y without their unit, $z with it.
job-library-travel = X{ $x } Y{ $y } Z{ $z }
job-library-work-zero-origin = 图纸原点
# $corner is a word of the project file: bottom-left, top-right, …
job-library-work-zero-stock = 毛坯 { $corner }
# $x and $y are lengths without their unit.
job-library-work-zero-point = 点 X{ $x } Y{ $y }
# A tool's cutting values: the slot (full-width) and clearing feeds and step downs with their units, the stepover a fraction.
job-library-cutting = 开槽 { $slot_feed } / { $slot_step_down }，清料 { $feed } / { $step_down } × { $stepover }，下刀 { $plunge }
# Converting the library (docs/specs/cutting-data.md §8): a material's values for a tool moved into the tool.
job-library-values-moved = { $material }：{ $tool } 的参数现已存为该刀具的 { $material } 切削数据
# A material's values for a tool uid the tool library doesn't have.
job-library-values-dropped = { $material }：刀具库中没有对应刀具（uid { $uid }）的参数已被丢弃
job-library-other-values = 其他参数
job-shapes-no-entry = 图形库中没有此条目
job-shapes-bad-name = “{ $name }”不能作为名称：1 到 { $most } 个字符，不能含 / \ : * ? " < > |，不能以点或空格开头
# A library tool put into a project: $id is its number there.
job-library-tool-there = 刀具 { $id }（已在项目中）
job-library-tool-added = 刀具 { $id }（已添加）
# $taken is the number the tool has in the library, taken in the project by another tool.
job-library-tool-added-as = 刀具 { $id }（编号改为 { $id }；{ $taken } 已被占用）
# How a project's tool or machine stands to the library entry it was copied from. $entry
# is "tool" (a library tool) or "profile" (a machine profile); $name the entry's name.
job-link-none = 不来自你的库
job-link-missing-named = 库{ $entry ->
    [profile] 档案
   *[tool] 刀具
}“{ $name }”已不在你的库中
job-link-missing = 其库{ $entry ->
    [profile] 档案
   *[tool] 刀具
}已不在你的库中
job-link-same = 来自库{ $entry ->
    [profile] 档案
   *[tool] 刀具
}“{ $name }”
# $changes lists what updating would change (job-library-change texts).
job-link-differs = 与库{ $entry ->
    [profile] 档案
   *[tool] 刀具
}“{ $name }”不一致：{ $changes }

## Importing a library file

# $list is "tools" or "machines", the list in the file.
job-import-empty = 此文件中没有任何{ $list ->
    [machines] 机床
   *[tools] 刀具
}。
# $names are the entries' names, separated by commas.
job-import-added = 已添加：{ $names }
job-import-new = 新条目：{ $names }
job-import-same = 已在库中：{ $names }
# $differences are job-library-change texts joined by semicolons.
job-import-replaced = 已替换：{ $name }（文件：{ $differences }）
job-import-kept = 保留你的：{ $name }（文件：{ $differences }）
job-import-differs = 与你的不同：{ $name }（文件：{ $differences }）
job-import-default = 默认：{ $name }
job-import-becomes-default = 成为默认：{ $name }
job-polygon-sides = 多边形边数为 { $least } 到 { $most }，当前为 { $got }
job-star-inner = 星形的内半径须大于 0 且小于其半径（{ $most }），当前为 { $got }
job-ellipse-axis = 椭圆的轴长必须大于 { $least }，当前为 { $got }

# Styles: operations saved by name (docs/specs/styles.md). $reason is in English.
job-style-unreadable = 样式“{ $name }”无法读取：{ $reason }
job-style-exists = 已存在名为“{ $name }”的样式（可替换它，或另起名称）
job-style-none = 没有名为“{ $name }”的样式
job-style-no-operation = 项目中没有工序 { $number }
job-style-tool-not-in-library = 刀具 { $tool } 不在你的库中：请先把它保存到库
# What differs between two styles of the same name: theirs and the other one's.
job-style-these-settings = 这些设置
job-style-other-settings = 对方设置
job-instance-twice = 两个实例的编号都是 { $id }
job-spline-points = { $closed ->
    [closed] 闭合
   *[open] 开放
}样条至少需要 { $least } 个点，当前为 { $got }
job-spline-closed-direction = 闭合样条曲线没有端点，不能设定方向
job-spline-direction-range = 必须大于 -π 且不超过 π 弧度（-180° 至 180°），实际为 { $got }
job-radii-count = 每个点一个半径：需要 { $wanted } 个，当前为 { $got }
job-radius-at-end = 开放折线的端点没有可倒圆的角
job-radius-not-a-corner = 其两边平滑相接或共线：没有可倒圆的角
job-radius-too-large = 相对相邻边太大：最大 { $most }
job-cove-beside-arc = 内弧需要两条直边：此拐角有一边是圆弧（正半径可对其倒圆）
job-cove-too-large = 内弧对相邻的边来说太大：最深 { $most }
job-radii-and-corner-radius = 请二选一：所有角共用一个圆角半径，或逐角点设置半径（此时圆角半径为 0）
