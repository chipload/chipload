# The setup sheet for the operator (crates/chipload-pipeline/src/sheet/,
# docs/specs/setup-sheet.md): an HTML page printed next to the machine. A length argument
# brings its own unit ("6 mm", "0.25 in"); $start, $end, $x, $y, $width, $step, $radius and
# $feed are numbers alone, in the sheet's units, as are $z and $peck where said. Names
# (project, tools, parts, operations, layers, files) are never translated.

sheet-title = 工艺单：{ $project }
# Only some of the project's parts were exported.
sheet-title-parts = 工艺单：{ $project }，{ $count } 个部件：{ $parts }
# The line under the title, its parts joined with " · ".
# With several setups, after the title: which one this sheet is for.
sheet-setup = 装夹“{ $name }”
sheet-post = 后处理器 { $post }
sheet-written-by = 由 { $by } 生成
# $length is "mm" or "in", $feed "mm/min" or "in/min".
sheet-units = 长度单位 { $length }，进给单位 { $feed }
sheet-gcode-inch = G 代码为英寸（G20）

## Stock and zero
sheet-stock-and-zero = 毛坯与零点
sheet-stock = 毛坯
# This text is HTML: keep &times; (the × sign). $width is a number alone.
sheet-stock-size = { $width } &times; { $length }，厚 { $thickness }
sheet-back-side = 背面
# $back is the setup that cuts the board's back.
sheet-back-side-value = { $back } 在板材翻面后加工背面。在此装夹完成前，板材保持原位不动。
sheet-turn-heading = 翻转板材
sheet-turn-left-right = 把板材左右翻转，绕其垂直中线：左边转到右边，原朝下的面朝上。
sheet-turn-top-bottom = 把板材上下翻转，绕其水平中线：底边转到顶边，原朝下的面朝上。
sheet-turn-pins = 把 { $diameter } 的销钉穿过销孔插入垫板，每孔一根。
sheet-turn-pins-down = 把销钉敲入，至少低于背面 { $depth }：背面加工时会铣过销钉位置。
sheet-mirrored = 已镜像
sheet-mirrored-left-right = { $part } 按左右镜像加工，绕其图形的中心线：为图纸的镜像。
sheet-mirrored-top-bottom = { $part } 按上下镜像加工，绕其图形的中心线：为图纸的镜像。
sheet-placed = 放置
sheet-placed-moved = { $part } 在绘制位置平移 { $dx }、{ $dy } 后加工。
sheet-placed-turned = { $part } 绕其图形中心旋转 { $angle }°，并平移 { $dx }、{ $dy } 后加工。
sheet-nested = 已排样
sheet-nested-text = { $count } 个实例按 { $gap } 间隙排样，距边缘 { $margin }；切削占 { $width } × { $height }，板材为 { $board_width } × { $board_height }。
sheet-inlay = 镶嵌
sheet-inlay-steps = 加工完成后：把镶件面朝下粘入装夹 { $setup }（{ $name }）的槽中，夹紧或加压直至贴合槽壁，待胶固化后，把镶件板材的背面锯或刨至底板表面。
sheet-inlay-steps-no-pocket = 加工完成后：把镶件面朝下粘入其槽中，夹紧或加压直至贴合槽壁，待胶固化后，把镶件板材的背面锯或刨至底板表面。
sheet-turn-no-dowels = { $front } 没有供销钉用的销孔：请在加工它之前添加，或改用板材角定位。
sheet-turn-corner = 把板材推入与 { $front } 相同的靠栅角。其尺寸必须正好是 { $width } × { $length }。
sheet-turn-picture = 图示为板材在机床上的摆放状态，背面朝上。
sheet-copies = 实例
sheet-part = 部件
sheet-dxf = DXF { $id }
# $placement says how the drawing was moved, turned and scaled.
sheet-dxf-placed = { $name }（{ $file }），{ $placement }
sheet-image = 图像 { $id }
sheet-image-placed = { $file }，图层 { $layer }，宽 { $width }，位于 X{ $x } Y{ $y }
sheet-text = 文字 { $id }
# $text is the text's first words in quotes, $font its font.
sheet-text-placed = { $text }，字体 { $font }，图层 { $layer }，高 { $height }，位于 X{ $x } Y{ $y }

## Where X0 Y0 is, said on the stock
sheet-zero-centre = 毛坯中心
sheet-zero-bottom-left = 毛坯左下角
sheet-zero-bottom-right = 毛坯右下角
sheet-zero-top-left = 毛坯左上角
sheet-zero-top-right = 毛坯右上角
# A zero away from the stock's bottom left corner: "25 mm right of and 10 mm above the
# stock's bottom left corner". $offset is one or two of the four below, joined with -and.
sheet-zero-from-corner = 毛坯左下角{ $offset }
sheet-zero-right-of = 右方 { $distance }
sheet-zero-left-of = 左方 { $distance }
sheet-zero-above = 上方 { $distance }
sheet-zero-below = 下方 { $distance }
sheet-zero-and = { $first }，且{ $second }
sheet-zero-outside = { $zero }（毛坯之外）
# Where Z0 is.
sheet-z-top = 毛坯顶面
sheet-z-bottom = 毛坯底面（垫板）

## A file's tools. $what is the tool: "6 mm end mill, 2 flutes".
# $xy is where X0 Y0 is, $z where Z0 is (texts above).
sheet-load-tool = 装上刀具 T{ $tool }（{ $what }）。在{ $xy }设 X0 Y0，在{ $z }设 Z0。
sheet-tool-change-m6 = 换刀（M6）为 T{ $tool }（{ $what }），按你的控制器方式执行。
sheet-change-tool = 换为刀具 T{ $tool }（{ $what }）。用此刀在{ $z }重新对 Z0；X0 Y0 保持不变。
# These two texts are HTML: keep &ldquo; and &rdquo; (the quotes round the tool's name).
# $rpm is the spindle speed, $spindle one of the two -spindle- texts.
sheet-tool-named = 刀具 T{ $tool }：&ldquo;{ $name }&rdquo;，{ $what }，{ $rpm } rpm，{ $spindle }。
sheet-tool = 刀具 T{ $tool }：{ $what }，{ $rpm } rpm，{ $spindle }。
sheet-spindle-cw = 顺时针（M3）
sheet-spindle-ccw = 逆时针（M4）
# The parts of $what, joined with ", ".
sheet-end-mill = { $diameter } 立铣刀
sheet-corner-radius = 圆角半径 { $radius }
sheet-drill = { $diameter } 钻头
# $angle in degrees.
sheet-vbit-angle = { $angle }° V 刀，{ $diameter }
sheet-vbit = V 刀，{ $diameter }
sheet-tip = 刀尖 { $diameter }
sheet-ball-nose = { $diameter } 球头刀
sheet-tapered-ball = { $angle }° 锥形球头刀，{ $diameter }
sheet-ball = 球头 { $diameter }
sheet-flutes = { $count } 刃

## The table of operations
sheet-column-operation = 工序
sheet-column-depth = 深度
sheet-column-feeds = 进给 / 下刀
sheet-column-entry = 进刀
sheet-column-tabs = 连接桥
sheet-column-time = 时间
# A part's row over its operations, numbered from 1.
sheet-part-row = 部件 { $number }：{ $name }
sheet-part-row-copies = 部件 { $number }：{ $name }，加工 { $count } 次
# An operation without a name.
sheet-operation = 工序 { $number }
# A drill's one feed: $feed is a number alone.
sheet-feed-down = { $feed } 下钻
# The kind column, its parts joined with ", ": "Profile, outside, climb, leaves 0.2 mm".
sheet-kind-profile = 轮廓
sheet-side-outside = 外侧
sheet-side-inside = 内侧
sheet-side-on = 沿线
sheet-kind-pocket = 挖槽，环形
sheet-climb = 顺铣
sheet-conventional = 逆铣
# $percent: the stepover in percent of the tool's diameter.
sheet-stepover = 步距 { $percent } %
sheet-kind-vcarve = V 型雕刻
sheet-kind-path = 沿路径，沿线
sheet-kind-chamfer = 倒角，宽 { $width }
sheet-kind-flute = 凹槽，斜坡 { $start } / { $end }
sheet-ramp-straight = 直线斜坡
sheet-ramp-curved = 曲线斜坡
sheet-pattern-lines = 填充，直线间距 { $spacing }，角度 { $angle }°
sheet-pattern-cross = 填充，交叉线间距 { $spacing }，角度 { $angle }°，两组夹角 { $between }°
sheet-pattern-rings = 填充，环形间距 { $spacing }
sheet-pattern-waves = 填充，波浪间距 { $spacing }，角度 { $angle }°，波长 { $wavelength }，波高 { $height }
sheet-pattern-dashes = 填充，虚线长 { $length }、间隙 { $gap }，行距 { $spacing }，角度 { $angle }°
sheet-pattern-herringbone = 填充，人字形，笔画长 { $length }，间距 { $spacing }，角度 { $angle }°
sheet-pattern-scales = 填充，鱼鳞形半径 { $radius }，行距 { $spacing }，角度 { $angle }°
sheet-pattern-sunburst = 填充，放射形，笔画长 { $length }，环距 { $spacing }，周向间距 { $pitch }
sheet-pattern-inside = 边缘内侧
sheet-pattern-on-line = 沿线
sheet-pattern-ramp = 端部斜坡 { $ramp }
sheet-kind-prism = 棱字
sheet-moulding-cove = 线脚，内弧 R { $radius }
sheet-moulding-roundover = 线脚，圆弧边 R { $radius }
sheet-moulding-ogee = 线脚，S 形 { $width } × { $depth }
sheet-moulding-bead = 线脚，珠边 R { $radius }
sheet-moulding-flute = 线脚，凹槽 R { $radius }
sheet-moulding-shape = 线脚，截面取自图形 S{ $shape }
sheet-moulding-left = 路径左侧
sheet-moulding-right = 路径右侧
sheet-moulding-round-ends = 端部圆头
sheet-moulding-tapered-ends = 端部在 { $length } 内收窄
sheet-stepover-mm = 步距 { $stepover }
sheet-kind-holes-drilled = 孔，钻削
sheet-kind-holes-bored = 孔，螺旋镗削
sheet-kind-surface = 表面铣，整个毛坯，往复走刀（顺铣与逆铣），步距 { $percent } %
sheet-kind-surface-part = 表面铣，其图形外加 { $margin }，环形走刀，步距 { $percent } %
# $surface is the text above; $distance half the tool's diameter.
sheet-kind-surface-past = { $surface }；越出毛坯边缘 { $distance }：请让压夹避开
sheet-kind-relief-zigzag = 模型 { $model } 浮雕，走刀线角度 { $angle }°，往复，步距 { $percent } %
sheet-kind-relief-one-way = 模型 { $model } 浮雕，走刀线角度 { $angle }°，单向，步距 { $percent } %
sheet-cuts-past = 超切 { $distance }
sheet-leaves = 留量 { $distance }
sheet-rest-after = 在 T{ $tool } 之后残料精修
sheet-rest-after-size = 在 T{ $tool }（{ $diameter }）之后残料精修
# $degrees: the sharpest corner angle that gets one.
sheet-dogbones = 拐角角至 { $degrees }° 设狗骨让位
sheet-tbones = 拐角角至 { $degrees }° 设 T 形让位
sheet-corner-choices = { $count } 个角点单独设置
# The depth column, its parts joined with ", ": "0 to 6, 2 per pass".
sheet-depths = { $start } 至 { $end }
sheet-depths-at-most = { $start } 至最大 { $end }
sheet-depths-drill = { $start } 至 { $end }（含钻尖）
sheet-pecks = 啄钻，每层 { $peck }
sheet-one-go = 一次钻到
sheet-per-turn = 每圈 { $step }
sheet-per-pass = 每层 { $step }
sheet-groove-width = 顶部宽 { $width }
sheet-one-pass = 单层
sheet-passes = { $count } 层
sheet-finish = 精修 { $stock }
sheet-skin = 薄层 { $thickness }
sheet-pocket-finish = 精修：侧壁 { $wall }，槽底 { $floor }
# The entry column.
sheet-entry-beside = 在毛坯旁下刀
sheet-entry-straight = 垂直下刀
sheet-entry-plunge = 直接下刀
sheet-entry-ramp = 斜坡 { $degrees }°
sheet-entry-helix = 螺旋 { $degrees }°
sheet-entry-helix-radius = 螺旋半径 { $radius }，{ $degrees }°
sheet-lead = 引入半径 { $radius }
# The tabs column: $count tabs, $width and $height numbers alone.
sheet-tabs = { $count } 个 × 宽 { $width }，高 { $height }
sheet-flanks = 侧边 { $degrees }°
sheet-tabs-none = 无
# Where the tabs are, when not evenly round the contour.
sheet-tabs-along-x = 沿 X（下边和上边）
sheet-tabs-along-y = 沿 Y（左边和右边）
# Under the table: how deep the tool goes. $z is a number alone; the parts are joined with ", ".
sheet-cuts-down = 切至 Z{ $z }：低于毛坯顶面 { $depth }
sheet-into-spoilboard = 深入垫板 { $depth }
sheet-through = 切穿毛坯
sheet-sticks-out = { $cut }。请确认刀具伸出长度足够。

## Watch out: the notes and the checker's findings
sheet-watch-out = 注意
sheet-nothing-reported = 无提示。
# $note is the post-processor's own note, as its file writes it.
sheet-post-note = 后处理器 { $post }：{ $note }
sheet-check = 校验：{ $finding }

## The picture's legend
sheet-legend-file = 文件 { $number }（T{ $tool }）
sheet-legend-tabs = 连接桥
sheet-legend-grey = 灰色：部件。只显示切削移动，不含快移。

## The time
sheet-time = 时间
sheet-pieces = 拼块
sheet-pieces-summary = { $count } 块，{ $columns } × { $rows }，以{ $joint ->
    [knobs] 拼图扣
   *[fingers] 榫指
}连接（尺寸 { $size }）。每块从独立板材切出，见下。
sheet-piece = 拼块 { $name }
sheet-piece-mark = 松夹前，先在背面用铅笔写上 { $name }。
sheet-pieces-glue-title = 拼装
sheet-pieces-glue = 先干拼试装：接缝按 { $clearance } 余量切出以便上胶。先拼每行，再拼行与行。
