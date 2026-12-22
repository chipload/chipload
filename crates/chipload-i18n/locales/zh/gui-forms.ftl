# The property forms: an operation, the job settings, tools, DXFs, pictures, texts, parts (crates/chipload-gui/src/app/forms/).

# Depths, shared by the operations. "Through": a button that sets the end depth through the stock.
forms-start-depth = 起始深度
forms-start-depth-hover = 切削从毛坯顶面向下多深处开始
forms-end-depth = 终止深度
forms-end-depth-hover = 切削到毛坯顶面向下多深处结束
forms-groove-width = 凹槽宽度
forms-groove-width-hover = 使用 V 刀时：凹槽在表面的宽度。修改它会联动设置终止深度。
forms-through = 切穿
forms-through-hover = 切穿毛坯：终止深度为板材厚度加毛坯下切深，并随厚度变化联动
forms-through-below = 毛坯以下
forms-through-below-hover = 切到毛坯底面以下多深，切入垫板。装夹的“毛坯”设定最大允许值（{ $depth }）
forms-oversize = 超切量
forms-oversize-disabled = 沿线加工的轮廓没有可超切的侧向
forms-step-down = 每层切深
# Indented under "Passes": the depth of each pass.

# Cutting direction (milling).
forms-direction = 铣削方向
forms-climb = 顺铣
forms-conventional = 逆铣

# Tabs' sloped sides.
forms-flank-angle = 连接桥侧边角度
forms-flank-angle-hover = 连接桥两侧自其平顶向下倾斜的程度。90° 为直边连接桥：刀具垂直上下。小于 90° 时刀具沿斜坡上下，因此经过连接桥后不会垂直下刀。沿侧边下行即是斜坡：非中心切削刀具的侧边不能陡于斜坡角度。
forms-flank-straight = 直边
forms-flank-feet = 两端各 { $length } 直脚

# How the tool goes down into the material.
forms-entry = 进刀方式
forms-entry-hover = 刀具切入材料的方式。斜坡沿刀路下降（轮廓绕环螺旋下降，沿路径往复下降，挖槽向外再回程斜降），螺旋（挖槽）绕小圈下降，因此刀具无需中心切削；两者都用切削进给。
forms-entry-plunge = 垂直下刀
forms-entry-ramp = 斜坡
forms-entry-helix = 螺旋
forms-entry-ramp-summary = 斜坡 { $angle }
forms-entry-helix-summary = 螺旋 r { $radius }，{ $angle }
forms-entry-with-lead = { $entry }，引入 { $radius }
forms-helix-radius = 螺旋半径
forms-helix-radius-hover = 刀具中心绕行的圆的半径：小于刀具半径，因此不会留下料芯
forms-ramp-angle-sub = 斜坡角度
forms-ramp-angle = 斜坡角度
forms-ramp-angle-hover = 刀具沿轮廓螺旋下降，坡度不超过此值，且每圈下降不超过一层切深：不会垂直扎进部件。每层先按此角度下坡，再平走；角度越陡斜坡越短。

# The operation kinds, in the form's title.
forms-kind-profile = 轮廓
forms-kind-pocket = 挖槽
forms-kind-vcarve = V 型雕刻
forms-kind-path = 沿路径
forms-kind-chamfer = 倒角
forms-kind-holes = 钻孔
forms-kind-surface = 表面铣
forms-kind-relief = 浮雕
forms-operation-number = 工序 { $number }

forms-name = 名称
forms-geometry = 几何图形
forms-whole-stock = 整个毛坯
forms-whole-stock-hover = 表面铣加工整个毛坯一次，无论实例如何
forms-use-selection = 使用所选
forms-use-selection-count = 使用所选（{ $count }）
forms-use-selection-hover = 替换为画布上选中的轮廓。
forms-use-selection-disabled = 请先在画布上选中轮廓

# A profile's side of the line.
forms-side = 加工侧
forms-side-inside = 内侧
forms-side-outside = 外侧
forms-side-on = 沿线
forms-side-choose = — 请选择 —

# Section titles and their folded summaries. "Cut": how the operation cuts (noun).
forms-section-cut = 切削
forms-profile-cut-summary = { $start }–{ $end } { $unit }，每层 { $step } { $unit }，{ $direction }，螺旋斜坡 { $ramp }°
forms-pocket-cut-summary = { $start }–{ $end } { $unit }，每层 { $step } { $unit }，{ $direction }
forms-path-cut-summary = { $start }–{ $end } { $unit }，每层 { $step } { $unit }，沿线
forms-chamfer-side-hover = 余料在哪里：图形外侧（部件外轮廓）或内侧（孔或挖槽边缘）
forms-chamfer-cut-summary = 宽 { $width }，深 { $depth }，{ $direction }
forms-chamfer-width = 宽度
forms-chamfer-width-hover = 倒角在表面的宽度，从线量到部件内。V 刀侧沿贴线走，刀尖留在余料中
forms-chamfer-depth = 深度
forms-chamfer-depth-value = 用 { $angle }° 刀切深 { $depth }
forms-chamfer-needs-vbit = 需要有角度的 V 刀
forms-chamfer-start-hover = 边缘所在深度，自毛坯顶面向下：顶面为 0，先前切出的台阶边缘则更大
forms-chamfer-passes = 分层
forms-chamfer-passes-hover = 关闭：整个倒角一刀完成。开启：分层切削，每层不超过该深度
forms-surface-cut-summary = { $start }–{ $end } { $unit }，每层 { $step } { $unit }，步距 { $stepover } × D
forms-relief-cut-summary = { $start }–{ $end } { $unit }，走刀线角度 { $angle }°，步距 { $stepover } × D
forms-relief-angle = 走刀线角度
forms-relief-zigzag = 往复
forms-vcarve-cut-one-pass = 自 { $start } 起，最深 { $end }，单层
forms-vcarve-cut-passes = 自 { $start } 起，最深 { $end }，{ $count } 层

# A pocket's clearing, in rings.
forms-section-clearing = 清料
forms-clearing-summary = 环形，步距 { $stepover } × D
forms-clearing-summary-rest = 环形，步距 { $stepover } × D，T{ $tool } 后残料精修
forms-stepover = 步距
forms-stepover-hover = 每圈前进的距离，按刀具直径的比例
forms-surface-stepover-hover = 每次走刀横向移动的距离，按刀具直径的比例
forms-surface-end-depth-hover = 从表面铣掉的量，自毛坯顶面向下
forms-surface-margin = 边距
forms-surface-margin-hover = 铣削区域超出所选图形多少：刀具半径覆盖到它们的角点
forms-section-entry-lead = 进刀与引入
forms-section-entry = 进刀

# V-carving.
forms-vcarve-start-depth-hover = 雕刻的表面，自毛坯顶面向下（0：顶面；更大则雕入挖槽槽底）
forms-vcarve-end-depth-hover = 刀尖最深到达处，自毛坯顶面（文件中的 end_depth）。较宽的笔画雕到此深度并会提示
forms-vcarve-passes-hover = 到达终止深度的层数。各层去除量相等，因此越往下越浅
forms-vcarve-pass-depths = 至 { $depths }
forms-passes = 层数
forms-passes-hover = 按此每层切深到终止深度共几层，每层一样深。修改它会设置每层切深
forms-depth-passes = 分层方式
forms-depth-passes-hover = 深度如何分层：等负载（每层去除量相同，越往下越浅）或普通逐层（等深分层，如挖槽；每层去除量比前一层多）
forms-depth-passes-equal-load = 等负载
forms-vcarve-step-down-hover = 每层最深下降量。各层相等，最后一层在终止深度
forms-ignore-kinks = 忽略折角
forms-ignore-kinks-hover = 轮廓折角小于此角度处不生成中心线分支，因此刀不会随曲线的每个小折角起伏。20° 时折角最多留下百分之几毫米；0° 则每个角都雕
forms-section-plug = 镶件
forms-plug-summary = 轮廓下切 { $start }，胶层间隙 { $gap }
forms-plug-start = 镶件起始深度
forms-plug-start-hover = 镶件轮廓在其板材上切多深：镶件面陷入槽中该深度。须大于起始深度、小于终止深度
forms-plug-gap = 胶层间隙
forms-plug-gap-hover = 板材比其轮廓多切的深度：终止深度减镶件起始深度。镶件背面高出底板该距离

# The operation's tool. "T3" is tool number 3.
forms-tool = 刀具
forms-tool-not-in-project = T{ $tool }（不在项目中）
forms-from-library = 来自你的库：
forms-use-cutting-values = 使用该刀具的切削参数
forms-use-cutting-values-hover = 来自库：进给 { $feed } / 下刀 { $plunge } { $feed_unit }，每层切深 { $step_down }，步距 { $stepover }

forms-section-feeds = 进给
forms-feed = 进给
forms-chip-load = 每齿进给
forms-chip-load-no-flutes = 未设刃数
forms-chip-load-no-rpm = 未设主轴转速
forms-chip-load-missing-hover = 请在刀具属性中设置：浏览器中的“刀具”，然后选择该刀具。
forms-flutes = 刃数
forms-flutes-hover = 刀具的切削刃数，用于计算每齿进给。不勾选：未知。
forms-plunge-feed = 下刀进给

# Rest machining: clear only what a larger tool left.
forms-rest-after = 残料跟随
forms-rest-after-hover = 只清除更大的刀具在这些图形中留下的余料：它留下的圆角和进不去的窄缝。请先用那把刀加工挖槽
forms-rest-none = 无
forms-rest-endmill = { $diameter } 立铣刀

# Square inside corners.
forms-corners = 拐角
forms-corners-hover = 圆刀具在内角留下的圆角：狗骨沿角中线切入，T 形沿较长边切入（缺口在较短边上），使方形部件能完全放入
forms-corners-round = 圆角
forms-corners-dogbones = 狗骨让位
forms-corners-tbones = T 形让位
forms-corners-disabled = 沿线加工的轮廓没有内角
forms-corners-up-to = 角度上限
forms-corners-up-to-hover = 只有这么尖或更尖的角才设让位（画得略有偏差的 90° 角也算）
forms-corners-chosen = { $count } 个角点单独设置
forms-corners-chosen-hover = 在画布上点击并单独设置的角点，不受上一行设置影响
forms-corners-reset = 重置
forms-corners-reset-hover = 每个角点恢复为上一行的设置

# Holes: drilled, or bored with an endmill round a helix.
forms-holes-drilled-pecks = 钻削，每层 { $peck }
forms-holes-drilled-once = 一次钻到
forms-holes-bore = 螺旋镗削，每圈 { $step }，{ $direction }
forms-holes-cut-summary = { $start }–{ $end } { $unit }，{ $method }
forms-holes-drill-end-depth-hover = 钻尖到达的深度，自毛坯顶面向下：全直径大约在再高 0.3 × 钻头直径处
forms-pecks = 啄钻深度
forms-pecks-hover = 每次钻该深度，中途退出孔口排屑
forms-in-pecks = 分层啄钻
forms-peck = 每层
forms-step-per-turn = 每圈进给
forms-step-per-turn-hover = 螺旋一圈最多下降量
forms-bore-ramp-angle-hover = 螺旋坡度不超过此值
forms-drill-feeds-summary = 下钻 { $feed } { $unit }
forms-drill-feed = 钻削进给

# How a profile holds its part.
forms-holding-none = 无
forms-holding-tabs = 连接桥
forms-holding-skin = 洋葱皮
forms-holding-skin-tabs = 洋葱皮 + 连接桥
forms-holding-summary-tabs = { $holding }：{ $count } 个 × 宽 { $width } { $unit }，高 { $height } { $unit }
forms-holding-summary-skin = { $summary }，留皮 { $thickness }
forms-section-holding = 固定方式
forms-hold-the-part = 固定部件
forms-hold-the-part-hover =
    切下的部件如何保持在原位。
    连接桥：切削底部留出的连接桥；部件保持连接，直到你切下它。
    洋葱皮：粗加工时四周留一层薄皮，之后工序的每一环都再走一圈把它切穿。最后那一圈时部件已可活动：若部件不能移动，请加连接桥。
forms-tab-count = 连接桥数量
# Where a profile's tabs go (docs/specs/tabs-along-grain.md): X and Y name the edges.
forms-tab-placement = 放置方式
forms-tab-placement-hover = 每个轮廓的连接桥放哪里，手工放置的除外
forms-tab-around = 环绕均布
forms-tab-around-hover = 沿轮廓均匀分布，避开拐角
forms-tab-along-x = 沿 X
forms-tab-along-x-hover = 放在轮廓沿 X 走向的上下两条边上，各一半。纤维方向与它们一致时连接桥易切落；垂直时夹得更牢
forms-tab-along-y = 沿 Y
forms-tab-along-y-hover = 放在轮廓沿 Y 走向的左右两条边上，各一半。纤维方向与它们一致时连接桥易切落；垂直时夹得更牢
forms-tab-width = 宽度
forms-tab-height = 高度
forms-tabs-placed = { $count } 个手工放置的连接桥
forms-tabs-placed-hover = 在画布上拖动、添加或移除的连接桥；没有连接桥的轮廓按上面的数量均匀放置
forms-tabs-reset = 重置
forms-tabs-reset-hover = 每个轮廓的连接桥按“放置方式”重新放置
forms-skin-thickness = 留皮厚度
forms-skin-thickness-hover = 最后一圈前保留在终止深度之上的薄层：最多一层切深，且薄于连接桥

# A profile's finishing pass.
forms-finish-none = 无
forms-finish-summary = 留 { $stock }，再走一圈
forms-finishing-pass = 精修
forms-finishing-pass-hover = 粗加工时侧壁留这么多余量，然后以全深度轻走一圈切掉：侧壁更干净、无台阶痕。精修圈在粗加工的开槽处下刀，绝不在已完成的侧壁上下刀。
forms-finishing-lap = 精修圈
forms-finishing-disabled = 沿线加工的轮廓没有侧壁可精修
# The material left on the wall for the finishing lap.
forms-finish-stock = 余量
# A pocket's finishing pass (docs/specs/pocket-finish.md §6).
forms-pocket-finish-summary = 侧壁 { $wall }，槽底 { $floor }
forms-pocket-finish-hover = 粗加工时在侧壁和槽底留少量余量，然后切掉：槽底走一遍平面，每条侧壁全深度走一圈。侧壁更干净无台阶痕，配合尺寸更精确。
forms-pocket-finish-tick = 粗加工后精修
forms-pocket-finish-rest = 残料挖槽本身就是轻度清修
forms-pocket-finish-wall = 侧壁余量
forms-pocket-finish-wall-hover = 每条侧壁（含岛屿）为全深度精修圈保留的余量
forms-pocket-finish-floor = 槽底余量
forms-pocket-finish-floor-hover = 保留在终止深度之上，供一遍平面精修；最多一层切深。切穿的挖槽没有槽底：设为 0

# A pocket's lead-in and lead-out.
forms-lead = 引入/引出
forms-lead-hover = 从已清区域圆弧切入侧壁、再圆弧切出，刀具从不在侧壁处停顿。没有空间的引入会缩短，或被省略（报告会说明）。
forms-lead-in-out = 引入与引出
forms-lead-radius = 半径

# The G-code's X0 Y0.
forms-work-zero = 工件零点 X Y
forms-work-zero-hover = 在 G 代码中成为 X0 Y0 的点。几何图形不移动。
forms-zero-drawing-origin = 图纸原点
forms-zero-stock-centre = 毛坯中心
forms-zero-stock-bottom-left = 毛坯左下角
forms-zero-stock-bottom-right = 毛坯右下角
forms-zero-stock-top-left = 毛坯左上角
forms-zero-stock-top-right = 毛坯右上角
forms-zero-point = 指定点
forms-zero-on-stock = 在毛坯上
forms-zero-on-stock-hover = 点击一个角点或中心：毛坯尺寸变化时零点保持在该位置
forms-zero-drawing-origin-button = 图纸原点
forms-zero-drawing-origin-hover = X0 Y0 位于图纸自身的 0,0 处
forms-zero-at = 位置
forms-zero-at-hover = 零点在图纸坐标中的位置。输入数值后它成为独立指定点。
forms-zero-note = G 代码的 X0 Y0 Z0。移动它不移动任何切削，只改变程序中的数字。在视图中选中它拖动：它吸附到毛坯角点、中心和图纸原点。

# An imported DXF.
forms-file = 文件
forms-units = 单位
forms-dxf-inch = inch（换算为 mm）
forms-shapes = 图形
forms-section-placement = 位置、旋转与缩放
forms-update-dxf = 从 DXF 或 SVG 更新…
forms-update-dxf-hover = 图纸的新版本：工序保留其图层
# A button (verb).
forms-remove = 移除
forms-remove-dxf-hover = 移除该图纸文件及其图形

# A picture traced into shapes.
forms-picture = 图片
forms-picture-pixels = { $width } × { $height } 像素
forms-traced-as = 描摹为
forms-traced-outlines = 轮廓
forms-traced-centre-lines = 中心线
forms-traced-none = 不描摹，作为绘图背景
forms-position = 位置
forms-picture-reset-position = 包围框角点回到 X0 Y0
forms-rotation = 旋转
forms-instance-number = 实例 { $number }
forms-instance-cut-hover = 不加工的实例保留在项目中，显示为虚线。
forms-instance-cut-check = 本实例
forms-instance-mirror-hover = 绕部件包围框中心镜像（先镜像后旋转）。顺铣仍保持顺铣。
forms-instance-angle-hover = 绕部件包围框中心旋转，逆时针度数。在视图中拖其圆形手柄旋转；90° 旋转在 3° 内吸附，按 Alt 自由旋转。
forms-instance-move-x = 平移 X
forms-instance-move-y = 平移 Y
forms-instance-move-hover = 镜像和旋转之后，它相对部件绘制位置的偏移。在视图中拖其虚影即可移动。
forms-instance-note = 与部件关联：部件的图形和工序也在此处加工。
forms-picture-rotation-hover = 逆时针度数，任意角度，绕图片中心。图片按原样描摹，之后旋转其图形。
forms-turn-ccw-hover = 逆时针 90°
forms-turn-cw-hover = 顺时针 90°
forms-picture-reset-rotation = 与图片一致（0°）
forms-width = 宽度
forms-picture-width-hover = 图片旋转前的宽度；高度随之联动
forms-picture-height = 高 { $height }
forms-layer = 图层
forms-picture-layer-hover = 其图形所在图层，供选择它的工序使用
forms-trace-settings = 描摹设置…
forms-trace-settings-hover = 阈值、平滑、轮廓或中心线，带预览
forms-remove-picture-hover = 移除该图片及其图形

# A text written in a built-in font.
forms-text = 文字
forms-text-hover = 文字内容；按回车换行
forms-font = 字体
forms-text-font-missing = 字体“{ $font }”不在这台电脑上。文字保留其字形并按原样加工；要修改内容或字号，请选择其他字体。移动和旋转仍可用。
forms-fonts-looking = 正在查找字体…
forms-font-recent = 最近使用
forms-font-builtin = 内置
forms-font-computer = 本机字体
forms-font-computer-none = 没有找到其他字体。请安装字体，或把字体文件放入设置文件夹的 fonts 文件夹。
forms-font-search = 搜索
forms-font-hover = 内置字体：普通、手写或展示体（用户指南：文字）
forms-height = 高度
forms-text-height-hover = 大写字母的高度
forms-anchor = 锚点
forms-anchor-hover = “位置”指什么：文字框的左下角，或其中心。居中锚点的文字在内容、字体或字号变化时保持居中
forms-anchor-corner = 左下角
forms-anchor-centre = 中心
forms-text-reset-position = 回到 X0 Y0
forms-text-arc = 沿圆弧排布
forms-text-arc-hover = 把文字沿其位置周围的圆排布，如圆形标牌
forms-text-arc-radius = 半径
forms-text-arc-radius-hover = 经过字形中部的圆的半径（基线上方半个大写字高）；同半径的顶部和底部文字共用一个圆环
forms-text-arc-side = 方位
forms-text-arc-side-hover = 顶部：字母立在外侧，顺时针阅读。底部：字母在底部立正，逆时针阅读
forms-text-arc-top = 顶部
forms-text-arc-bottom = 底部
forms-text-arc-angle = 角度
forms-text-arc-angle-hover = 文字绕其圆自正上方（顶部）或正下方（底部）逆时针转过的角度；按对齐方式以其中心、起点或末尾落位
forms-text-arc-angle-reset = 回到正上或正下
forms-text-arc-centre-hover = 文字圆心在毛坯上的位置，{ $unit }
forms-text-line = 排布线
forms-text-line-hover = 文字沿什么排布：直线、绕其位置的圆，或绘制的图形
forms-text-straight = 直线
forms-text-along = 沿图形
forms-text-along-hover = 把文字沿绘制的图形排布（椭圆、样条、折线…）；图形变化时字形随之跟随
forms-text-along-none = 请先绘制一个用于排布的图形
forms-text-along-shape = 图形
forms-text-along-shape-hover = 字形中部沿其行进的绘制图形；在其属性勾选“构造线”可避免它被加工
forms-text-along-reversed = 反向
forms-text-along-reversed-hover = 逆着图形自身方向阅读。无论正向反向，字母都立在阅读者的左侧：在绘制的椭圆或圆上，反向即沿其顶部
forms-text-along-offset = 偏移
forms-text-along-offset-hover = 排布线在图形朝字形左侧方向的距离（外侧，沿椭圆顶部）；负值朝其右侧
forms-text-along-position-hover = 文字落在图形上最接近此点的位置，{ $unit }：按对齐方式以其中心、起点或末尾落位
forms-text-rotation-hover = 逆时针度数，任意角度，绕文字中心
forms-text-reset-rotation = 水平（0°）
forms-align = 对齐
forms-align-hover = 各行之间如何对齐
forms-align-left = 左对齐
forms-align-centre = 居中
forms-align-right = 右对齐
forms-letter-spacing = 字距
forms-letter-spacing-hover = 字母之间的额外间距；0：按字体自身
forms-line-spacing = 行距
forms-line-spacing-hover = 从一行基线到下一行基线，以大写字高计
# After the number: "1.2 × height".
forms-line-spacing-suffix = × 字高
forms-text-layer-hover = 其字形所在图层，供选择它的工序使用
forms-size = 尺寸
forms-remove-text-hover = 移除该文字及其字形

# The job settings. "Stock": the material the parts are cut from.
forms-job-settings = 机床
forms-section-stock = 毛坯
forms-stock-size = 尺寸
forms-thickness = 厚度
forms-material = 材料
forms-material-hover = 你的刀具按材料的进给参数，来自“库 > 材料”。选择一种材料后，每道工序（包括之后新增的）都采用该材料及其参数。毛坯保持不变
forms-material-none = 无
forms-material-not-in-library = { $name }（不在你的库中）
forms-material-from = 来自 { $name }
forms-material-from-hover = 进给、每层切深和步距采用该材料对此刀具的参数
forms-material-changed = 已从 { $name } 更改
forms-material-use = 采用 { $name } 的参数
forms-material-use-hover = 按该材料对此刀具的参数加工
forms-material-save = 保存到 { $name }
forms-material-save-hover = 把这些进给、每层切深和步距保存为该材料对此刀具的参数，供以后的任务使用
forms-material-not-in = { $name } 没有此刀具的参数
forms-material-no-values = { $name }（此刀具无参数）
forms-op-material-hover = 你的刀具按材料的进给参数，来自“库 > 材料”：工序采用该材料对其刀具的参数，更换刀具时随之更新
forms-max-overcut = 毛坯下最大切深
forms-max-overcut-hover = 切削允许低于毛坯多深（切入垫板）。范围内的切削会提示；更深的会被拒绝。
forms-stock-position = 毛坯位置
forms-stock-corner-at-origin = 角点在图纸原点
forms-stock-corner-at-origin-hover = 板材左下角对齐图纸的 0,0：绘制所用坐标即板材坐标，全部为正
forms-stock-centred-on-origin = 以图纸原点为中心
forms-stock-centred-on-drawing = 居中于图纸
forms-stock-margin = 边距
forms-stock-fits-hover = 图纸轮廓加上四周边距，居中于图纸；随图纸变化
forms-stock-fit = 轮廓 + 边距
forms-stock-fit-hover = 把毛坯居中于图纸轮廓，尺寸取轮廓加边距，随图纸联动
forms-stock-fixed-size = 固定尺寸
forms-stock-fixed-size-hover = 输入你手头要用的板材尺寸：可居中于图纸轮廓，或左下角对齐图纸原点（见下方“毛坯位置”）
forms-drawing-size-note = 图纸 { $size }
forms-zero-summary = X0 Y0 { $xy } · Z0 { $z }
forms-material-each-op = 每道工序可在其刀具下方自选材料。
forms-drawing-size-hover = 图纸轮廓的尺寸（将被加工的内容；不含构造几何）。生成后，报告中有加工轮廓加刀具的尺寸
forms-z-zero = Z 零点
forms-z-zero-top = 毛坯顶面
forms-z-zero-bottom = 毛坯底面
forms-machine-summary = { $post }，安全高度 Z { $safe_z }，{ $spindle }
forms-section-machine = 机床
forms-from-profile = 来自档案
forms-edit-here = 就地修改
forms-edit-here-hover = 只为本项目修改机床数值；保持关联，并显示差异
forms-safe-z-job = 安全高度 Z（本任务）
forms-safe-z-hover = 侧向快移的高度，高于毛坯及其压夹

# The project's tools.
forms-tools = 刀具
forms-add-from-library = 从库添加…
forms-new-tool = 新建刀具
forms-tool-not-used = 未使用
# $operations: a list of operation numbers, "1, 3".
forms-tool-used-by = 工序 { $operations }
forms-tool-not-used-long = 没有工序使用
forms-tool-cuts = 用于工序 { $operations }
forms-tool-number = 刀号
forms-tool-number-hover = 刀具的编号：G 代码中的 T。使用它的工序随之联动。
forms-tool-number-taken = T{ $number } 已被另一把刀具占用
forms-remove-tool = 移除刀具
forms-remove-tool-disabled = 被工序 { $operations } 使用；请先给它们换刀
# An icon button that puts a value back.
forms-reset = 重置

# A DXF's position, rotation and scale.
forms-dxf-reset-position = 回到文件中的位置（旋转和缩放保留）
forms-bottom-left = 左下角
forms-bottom-left-hover = 图纸角点距毛坯左下角 { $margin } 处
# A button: centre the drawing on the stock.
forms-centre = 居中
forms-centre-hover = 图纸中心对准毛坯中心
forms-dxf-rotation-hover = 相对文件原始方向逆时针的度数，任意角度，绕图纸中心
forms-dxf-reset-rotation = 回到文件原始角度（0°）
forms-scale = 缩放
forms-scale-hover = 相对文件原始尺寸，绕图纸中心。刀具尺寸、深度和连接桥不缩放。
forms-dxf-reset-scale = 回到文件原始尺寸（× 1）

# A part: a group of operations cut one after the other.
forms-part-number = 部件 { $number }
# Label of the on/off checkbox (verb): whether the part is cut.
forms-part-cut = 加工
forms-part-cut-hover = 关闭：部件及其工序保留在项目中，不加工
forms-part-cut-check = 本部件及其工序
forms-part-mirror = 镜像
forms-instance-setup = 装夹
forms-part-boards = 加工位置
forms-part-boards-none = 未放置
forms-part-boards-count = { $count } 个装夹
forms-part-stock = 毛坯
forms-part-stock-hover = 部件从什么材料切出。不移动任何东西：放在其他毛坯的板材上时，部件会给出提示和移动按钮
forms-part-stock-any = 任意板材
forms-part-stock-any-material = 任意
forms-part-stock-thickness-hover = 勾选：部件从该厚度的板材切出
forms-part-stock-elsewhere = 本部件所在板材与其毛坯不符
forms-part-stock-move-to = 移到 { $setup }（{ $stock }）
forms-part-stock-move-new = 移到新的 { $stock } 装夹
forms-part-stock-move-hover = 部件的每个实例都移动；其切穿毛坯的深度随该板材联动
forms-part-mirror-hover = 绕部件图形的中心线镜像加工；图纸保持原样。内侧仍是内侧，顺铣仍是顺铣
forms-part-mirror-none = 未镜像
forms-active = 当前
forms-active-hover = 新工序加入当前部件。右键部件可设为当前
forms-active-yes = 是：新工序加入此处
forms-activate = 设为当前
forms-operations = 工序
forms-operations-none = 还没有
forms-copies-one = 单件
forms-copies = 实例
forms-parts-note = 部件依次加工，每个部件连同其实例一起完成。
forms-setup = 装夹
forms-setup-cut = 加工它
forms-setup-cut-hover = 关闭：保留，但其部件均不加工
forms-setup-cut-check = 本装夹及其部件
forms-setup-parts = 部件
forms-setup-board = 板材
forms-setup-board-hover = 另一装夹的背面是同一块板材翻面：共用其毛坯和工件零点，切削自动镜像
forms-setup-board-own = 独立板材
forms-setup-board-back = { $setup } 的背面
forms-setup-turn = 翻转方式
forms-setup-turn-hover = 板材如何翻面：绕垂直中线（左右翻）或水平中线（上下翻）
forms-setup-turn-left-right = 左右翻
forms-setup-turn-top-bottom = 上下翻
forms-setup-register = 复位方式
forms-setup-register-hover = 穿过翻转轴上销孔的定位销让板材精确复位；靠栅角定位要求板材尺寸精确
forms-setup-register-pins = 定位销
forms-setup-register-corner = 靠栅角
forms-setup-dowels = 销孔
forms-setup-dowels-there = 工序 { $number }
forms-setup-add-dowels = 添加销孔
forms-setup-add-dowels-hover = 翻转轴上、边距内的两个孔，随 { $front } 先加工：切穿板材并深入垫板 8 mm，供 8 mm 销钉使用
forms-setup-back-side = 背面
forms-setup-back-side-hover = 本板材翻面后的装夹，用于另一面的加工
forms-setup-back-none = 无
forms-setup-add-back = 添加背面
forms-setup-add-back-hover = 新装夹 = 本板材翻面，并有自己的部件。背面按从正面透过板材看的方向绘制：其切削自动镜像
forms-setup-dowels-open-hover = 打开加工销孔的工序
forms-setup-remove-dowels-hover = 移除销孔：其工序和两个圆
forms-setup-place-dowels = 重新放置
forms-setup-place-dowels-hover = 把销孔移到当前应放的位置，避开两面现有的切削区域；设在第一个销上的工件零点随之移动。只能在正面加工之前：之后销孔已钻削
forms-setup-dowels-none = 还没有
forms-setup-dowels-none-hover = 背面以定位销复位，而 { $front } 还没有销孔
forms-shared-with-front = { $back } 是 { $front } 的板材翻面：共用其毛坯和工件零点。请在那里修改。
forms-open-front = 打开 { $front }
forms-thinner-after-surfacing = 经 { $front } 表面铣后，其板材厚 { $thickness }。
forms-setup-make-active = 设为当前装夹，以修改其板材和零点
forms-remove-setup = 移除装夹
forms-copies-hover = 部件的再次放置：每个实例加工相同的图形和工序，被移动、旋转或镜像。从部件右键菜单添加，或在下方生成网格。点击画布上的实例可移动或旋转。
forms-instances-none = 全部移除
forms-instances-grid = 生成网格
forms-grid-columns = 列数
forms-grid-rows = 行数
# Instance to instance distance, in X and in Y.
forms-pitch-x = 间距 X
forms-pitch-y = 间距 Y
forms-gap = 间隙
forms-gap-hover = 按使相邻切削之间留下该间隙的间距生成网格。
forms-order = 顺序

# The machine. "Post": the post-processor that writes the G-code.
forms-post = 后处理器
forms-post-yours = { $name }（自有）
forms-post-folder-hover = 你的自有后处理器放在 { $folder }
forms-post-builtin-hover = 内置后处理器
forms-gcode-units = G 代码单位
forms-gcode-units-hover = G 代码的单位：mm（G21）或 inch（G20），按控制器设置。项目中其他内容仍以 mm 为准
forms-gcode-mm = mm（G21）
forms-gcode-inch = inch（G20）
forms-spindle = 主轴
forms-spindle-cw = 正转（M3）
forms-spindle-ccw = 反转（M4）
forms-max-feed = 最大进给
forms-tool-changes = 换刀方式
forms-tool-changes-hover = 多把刀具时：每把刀具一个 G 代码文件（文件间换刀并重对 Z 零点），或一个带 M6 换刀的文件由传输软件处理（GRBL 本身拒绝 M6）
forms-tool-change-files = 每把刀具一个文件
forms-tool-change-program = 单文件带 M6（由传输软件换刀）
forms-travel = 行程 X Y Z
forms-max-feed-not-set = 未设置
forms-path-blend = 路径圆滑
forms-path-blend-hover = LinuxCNC 允许圆滑拐角以保持连续移动的距离（G64 P）：0 为每个角都停；最大 0.05 mm。不勾选时用后处理器的值。
forms-path-blend-default = { $value }（后处理器默认）
forms-travel-not-checked = 不检查
forms-revert-hover = “{ $name }”的值为 { $value }：点击采用
forms-post-yours-copied = 自有后处理器，已复制入项目
forms-post-changed = 你的后处理器文件已更改
forms-post-update = 更新
forms-post-update-hover = 把现在的后处理器复制进项目
forms-post-file-missing = 自有；项目保留其副本（原文件已不存在）

# A tool's values.
forms-tool-type = 类型
forms-diameter = 直径
forms-diameter-hover = 切削直径，而非刀柄直径：V 刀取其刃口最宽处
forms-spindle-speed = 主轴转速
forms-centre-cutting = 中心切削
forms-yes = 是
forms-no = 否
forms-unknown = 未知
forms-angle = 角度
forms-angle-hover = V 刀的刃夹角；V 型雕刻必需
forms-tip = 刀尖
forms-tip-hover = 平刀尖的直径；未设置按尖刀处理
forms-pointed = 尖刀
forms-corner-radius = 圆角半径
forms-corner-radius-hover = 其圆角半径，即圆鼻刀：浮雕按真实形状加工，挖槽在侧壁保留圆角。未设置：方角
forms-square = 方角

# A rest pass of a pocket: a smaller tool clears what the one before left.
forms-rest-pass-of = 工序 { $number }
forms-rest-pass-of-named = 工序 { $number }（{ $name }）
forms-rest-pass-facts = { $start }–{ $end } { $unit }，超切 { $clearance } { $unit }，{ $direction }
forms-rest-pass = 残料精修
forms-rest-of = 残料属于
forms-rest-of-hover = 它加工其挖槽的图形和深度，只清除前一刀具留下的余料
# A button: show the pocket.
forms-open = 打开
forms-from-pocket = 来自挖槽
forms-after-tool = 跟随刀具
forms-after-tool-hover = 它清除该刀具留下的余料：挖槽的，或前一道精修的
forms-cut-it = 加工
forms-cut-it-hover = 关闭：保留，但不加工
forms-rest-pass-note = 在与所属挖槽相邻且用同一把刀的挖槽之后加工，所有残料精修连在一起：小刀只进场一次。
forms-remove-rest-pass = 移除残料精修
forms-floor-pass = 槽底精修
forms-floor-of = 槽底属于
forms-floor-of-hover = 它把其 V 雕的图形加工到终止深度，避开倾斜的槽壁
forms-from-vcarve = 来自 V 雕
forms-floor-pass-facts = { $start }–{ $end } { $unit }，距轮廓内缩 { $inset } { $unit }
forms-floor-pass-note = 在与其 V 雕相邻且用同一 V 刀的 V 雕之前加工，所有槽底精修连在一起。立铣刀够不到的地方，V 刀沿中心线清理。
forms-remove-floor-pass = 移除槽底精修
forms-floor-hint = 会留下部分槽底：不超过 { $largest } 的立铣刀可全部清除。
forms-floor-hint-library = 你的库中：{ $tools }

# Font styles, headings in the font list.
forms-font-plain = 普通
forms-font-script = 手写
forms-font-display = 展示
forms-font-single-line = 单线
forms-font-arabic = 阿拉伯文
forms-explode-dxf = 分解…
forms-explode-dxf-hover = 把此 DXF 的图形转为可编辑的绘制图形；与 DXF 文件的关联解除

## The Statistics section of an operation (docs/specs/operation-statistics.md)
forms-section-statistics = 统计
forms-statistics-time = 时间
# A length ("1.4 m", "850 mm") and the time its moves take ("5 min 5 s").
forms-statistics-length-time = { $length }，{ $time }
forms-statistics-cutting = 切削
forms-statistics-cutting-hover = 侧向的进给移动：直线、圆弧、斜坡和螺旋，按 3D 长度计
forms-statistics-plunging = 下刀
forms-statistics-plunging-hover = 垂直上下的进给移动：下刀和钻孔
forms-statistics-rapids = 快移
forms-statistics-rapids-hover = 快速移动（G0），含上下移动
forms-statistics-lifts = 抬刀次数
forms-statistics-lifts-hover = 刀具快移上升的次数：路径之间，以及啄钻的每次提刀
forms-statistics-copies = 含部件在内，按 { $copies } 个实例计。
forms-statistics-generate = 按 F5 生成后查看统计。
forms-statistics-generating = 生成中…
forms-statistics-failed = 未生成：见报告。
forms-statistics-off = 关闭：不加工。
# Short, beside the folded section's title.
forms-statistics-out-of-date = 已过期
forms-statistics-not-generated = 未生成
forms-statistics-off-summary = 关闭
forms-statistics-operations-hover = 此处统计的工序及其残料、槽底精修：将被加工的那些
forms-statistics-empty = 没有工序。
forms-statistics-empty-summary = 无工序
forms-slot-feed = 开槽进给
forms-slot-feed-hover = 全宽圈的进给：每个深度的第一圈，以及每个分支的第一圈。留空：用进给
forms-slot-step-down = 开槽每层切深
forms-slot-step-down-hover = 全宽圈按不大于此值的步距降到每个深度，然后其余圈一次性切掉整个切深
forms-pocket-step-down-hover = 每个深度层最深下降量；步距处的环一次性切掉它
forms-material-speed-differs = { $name } 的参数对应 { $rpm } rpm；刀具当前为 { $runs }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
forms-relief-depth = 深度
forms-relief-depth-hover = 浮雕多深：取其模型的深度。在此修改会改变模型，以及它的所有浮雕
forms-relief-stepover-hover = 走刀线之间的距离，按刀具直径的比例：越小越平滑、越慢
forms-relief-ridge = 残料棱高
forms-relief-ridge-hover = 球头刀在平面上留下的走刀线间残料棱的高度。低于 0.02 mm 时木材上看不出来；更细的步距只会更耗时
forms-relief-deep = 仅用此刀切深 { $depth }：请添加粗加工（右键浮雕），避免球头刀一次切完
forms-section-rim = 边框
forms-rim-none = 无
forms-rim-summary = { $shape } 周围 { $width }，{ $angle }° 斜坡
forms-rim-hover = 在浮雕槽底四周留一圈平面，再以斜坡升至板材表面：模型不立于沟槽中，每条走刀线都从表面起刀
forms-rim-shape = 形状
forms-rim-outline = 轮廓
forms-rim-box = 外接框
forms-rim-width = 平面宽度
forms-rim-width-hover = 槽底平面从轮廓或模型外接框向外延伸多远
forms-rim-corner = 圆角半径
forms-rim-ramp = 斜坡
forms-rim-ramp-hover = 从平面升至板材表面的坡度，自水平面计：45° 时水平延伸等于浮雕深度；90° 为垂直墙
forms-relief-angle-hover = 走刀线相对 X 的方向。与模型长边成角度的走刀线留下的刀痕更少
forms-relief-zigzag-hover = 沿走刀线往复，或每条线单向、之间抬刀
forms-roughing-pass = 粗加工
forms-roughing-of = 粗加工对象
forms-roughing-of-hover = 此粗加工在其精修前处理的浮雕
forms-from-relief = 来自浮雕
forms-roughing-facts = { $start }–{ $end } { $unit }，走刀线角度 { $angle }°
forms-roughing-step-down-hover = 层间距离：材料逐层去除
forms-roughing-allowance = 余量
forms-roughing-allowance-hover = 为精修在模型上全部保留的量：陡峭面也包括
forms-roughing-note = 在浮雕之前紧挨着加工。它永不切得比精修可达范围更宽，程序经校验保证余量不切到模型。
forms-remove-roughing = 移除粗加工
forms-smoothing-pass = 平滑
forms-smoothing-of = 平滑对象
forms-smoothing-of-hover = 此平滑在其粗加工之后处理的浮雕
forms-smoothing-facts = { $start }–{ $end } { $unit }
forms-smoothing-angle = 走刀线角度
forms-smoothing-angle-hover = 走刀线相对 X 的方向。与粗加工走刀线交叉，去除其留下的台阶
forms-smoothing-allowance-hover = 为精修在模型上保留的量：通常与粗加工相同
forms-smoothing-note = 在粗加工之后、浮雕之前加工，沿表面走一遍。程序经校验保证余量不切到模型。
forms-remove-smoothing = 移除平滑
forms-add-smoothing = 添加平滑
forms-add-smoothing-hover = 粗加工刀具沿表面再走一遍，走刀线与其交叉，去除坡面上留下的台阶
forms-rim-hull = 轮廓外扩
forms-rim-hull-hover = 边框轮廓外扩程度：0 % 完全跟随模型轮廓（含缺口）；越大先填平窄缺口再填宽的；100 % 像橡皮筋一样环绕模型（其凸包）。斜坡保持其角度。
forms-picture-white-high = 白色为高处
forms-picture-white-high-hover = 图片的白色部分是浮雕顶部、黑色是底部；取消勾选则深度图反向
forms-picture-smoothing = 平滑
forms-picture-smoothing-hover = 对高度施加模糊，半径按板材尺寸：去除像素噪点和照片颗粒；0 保持图片原样
forms-picture-background = 背景
forms-picture-background-hover = 最深不超过此比例的灰度视为背景而非模型：轮廓绕其余部分生成，边框再绕轮廓。0 % 取整张图
forms-picture-gamma = 伽马
forms-picture-gamma-hover = 高度曲线变形：大于 1 时低处更平、顶部更陡，小于 1 则相反；1 为图片原样
forms-picture-kind = 类型
forms-picture-kind-hover = 深度图：图片亮度即高度。膨胀：其黑白图形各自从边缘隆起，用于标志和文字
forms-picture-kind-depth = 深度图
forms-picture-kind-inflate = 膨胀
forms-picture-threshold = 阈值
forms-picture-threshold-hover = 深于此阈值的灰度为黑色，即图形。“自动”从图片中选取
forms-picture-automatic = 自动
forms-picture-invert = 反色
forms-picture-invert-hover = 白色是图形，而不是黑色
forms-picture-profile = 截面
forms-picture-profile-hover = 图形从边缘隆起的方式：圆形，如软垫；直线，沿笔画成脊线，如凿刻
forms-picture-profile-round = 圆形
forms-picture-profile-straight = 直线
forms-picture-reach = 隆起范围
forms-picture-reach-hover = 图形从边缘向内隆起多远：更宽的部分保持全深不再升高。“自动”：取最宽图形的半宽，使全部持续升高。文字类取约半个笔画宽
forms-kind-flute = 凹槽
forms-flute-cut-summary = 深 { $depth }，斜坡 { $start } / { $end }，{ $shape }
forms-flute-start-hover = 凹槽端部所在深度，自毛坯顶面向下：顶面为 0，更大则凹槽位于挖槽槽底
forms-flute-depth = 深度
forms-flute-depth-hover = 凹槽中部的深度，自毛坯顶面向下
forms-flute-width-value = 顶部宽 { $width }
forms-flute-passes-hover = 关闭：整条凹槽一刀完成。开启：分层切削，每层不超过该深度，各层走相同斜坡
forms-flute-ramp-start = 起始斜坡
forms-flute-ramp-start-hover = 从图形第一端（按绘制方向）起多长内凹槽达到其深度。0：直角端
forms-flute-ramp-end = 末端斜坡
forms-flute-ramp-end-hover = 距图形最后一端多远处凹槽开始抬起。0：直角端
forms-flute-ramp = 斜坡
forms-flute-ramp-hover = 直线：均匀渐变。曲线：表面处最陡、渐入槽底，斜坡结束处不留痕
forms-ramp-straight = 直线
forms-ramp-curved = 曲线
forms-kind-pattern = 填充
forms-section-pattern = 填充
forms-pattern = 填充
forms-pattern-summary = { $kind }，间距 { $spacing }
forms-pattern-lines = 直线
forms-pattern-cross = 交叉线
forms-pattern-rings = 环形
forms-pattern-waves = 波浪
forms-pattern-spacing = 间距
forms-pattern-spacing-hover = 从一条凹槽中心到下一条
forms-pattern-angle = 角度
forms-pattern-angle-hover = 直线相对 X 轴的方向，逆时针
forms-pattern-between = 两组夹角
forms-pattern-between-hover = 两组线之间的角度：90° 得正方形，60° 得菱形
forms-pattern-wavelength = 波长
forms-pattern-height = 波高
forms-pattern-height-hover = 波浪从波峰到波谷的高度
forms-pattern-inside = 边缘内侧
forms-pattern-inside-hover = 开启：凹槽距线半个凹槽宽处停止，不进入孔中。关闭：切到线
forms-pattern-cut-summary = 深 { $depth }
forms-pattern-width-value = 每条凹槽顶部宽 { $width }
forms-pattern-ends = 端部
forms-pattern-ends-hover = 0：直角端。更大：每条凹槽在该长度内斜坡切入切出，V 刀下端部收成尖
forms-kind-prism = 棱字
forms-prism-cut-summary = 边缘最深 { $depth }，{ $direction }
forms-prism-start-hover = 表面所在深度，自毛坯顶面向下：顶面为 0，更大则棱字位于挖槽槽底
forms-prism-max-depth = 最大深度
forms-prism-max-depth-hover = 关闭：边缘按图形和刀锥切到所需深度，棱在表面。开启：切深不超过此值，顶部平坦：斜切边图形
forms-prism-flat-top = 平顶
forms-prism-deepest-value = 用 { $angle }° 刀边缘最深 { $depth }
forms-pattern-dashes = 虚线
forms-pattern-herringbone = 人字
forms-pattern-scales = 鱼鳞
forms-pattern-sunburst = 放射
forms-pattern-length = 笔画长度
forms-pattern-gap = 间隙
forms-pattern-radius = 半径
forms-pattern-pitch = 周向间距
forms-pattern-pitch-hover = 每个环上笔画之间的距离
forms-pattern-whole = 只用完整笔画
forms-pattern-whole-hover = 开启：被图形边缘或孔截断的笔画不绘制，每条笔画保留两端锥形。关闭：笔画在边缘处截断
forms-kind-moulding = 线脚
forms-moulding-cove = 内弧
forms-moulding-roundover = 圆弧边
forms-moulding-ogee = S 形
forms-moulding-bead = 珠边
forms-moulding-flute = 凹槽
forms-moulding-shape = 绘制图形
forms-moulding-left = 路径左侧
forms-moulding-right = 路径右侧
forms-moulding-summary = { $profile }，{ $side }
forms-section-profile = 截面
forms-moulding-profile = 截面
forms-moulding-width = 宽度
forms-moulding-shape-id = 图形
forms-moulding-shape-hover = 作为截面读取的绘制开放图形：横向朝右、纵向朝上；请画成构造线
forms-moulding-side-hover = 截面所在侧：闭合路径的外侧或内侧，开放路径按绘制方向的左侧或右侧
forms-moulding-square = 直角端
forms-moulding-round = 圆头端
forms-moulding-taper = 收窄端
forms-moulding-ends = 端部
forms-moulding-ends-hover = 线脚在开放路径端部的收尾：垂直于端点，或绕端点如提刀收尾，或渐隐入板材
forms-moulding-taper-length = 收窄长度
forms-moulding-cut-summary = 步距 { $stepover }，{ $direction }
forms-moulding-stepover = 步距
forms-moulding-stepover-hover = 横穿截面的走刀间距：越小越平滑
forms-moulding-preview-hover = 截面按真实比例显示：板材带切出的线脚，路径在标记处
forms-section-pieces = 拼块
forms-pieces-on = 拼块加工
forms-pieces-on-hover = 图形大于你的板材时，按拼图方式加工：接缝把它分成各自能放入一块板材的拼块，以拼图扣或榫指连接。每块拼块是独立程序。
forms-pieces-off = 单块板材
forms-pieces-board = 板材
forms-pieces-board-hover = 你手头的板材：每块拼块连同其接缝和边距须能放入一块。
forms-pieces-grid = 网格
forms-pieces-grid-auto = 能放下的最少块数
forms-pieces-joint = 接缝形式
forms-pieces-knobs = 拼图扣
forms-pieces-fingers = 榫指
forms-pieces-size = 接缝尺寸
forms-pieces-size-hover = 拼图扣头部宽度，或榫指长度。其最紧曲线须适合切除刀具：拼图扣的尺寸最多五分之一为刀具半径加超切量。
forms-pieces-spacing = 间距
forms-pieces-spacing-hover = 沿接缝从扣到扣，或一个榫指加一个间隙：至少两个接缝尺寸。
forms-pieces-clearance = 胶缝
forms-pieces-clearance-hover = 接缝处两块拼块之间留给胶水的空间。每块各出一半。
forms-pieces-shift-x = 沿 X 偏移接缝 { $seam }
forms-pieces-shift-y = 沿 Y 偏移接缝 { $seam }
forms-pieces-shift-hover = 把接缝从均匀位置移开，避开字母或狭窄处。
