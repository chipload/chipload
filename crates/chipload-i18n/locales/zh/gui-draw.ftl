# Drawing shapes with the mouse: the status bar while drawing, and snapping
# (crates/chipload-gui/src/draw.rs). Esc, Enter and Backspace are keyboard keys; the
# grid is the step clicks are rounded to, e.g. "1 mm".

draw-status-circle-start = 绘制圆：点击圆心（网格 { $grid }，Esc 取消）
draw-status-circle = 绘制半径 { $radius } 的圆：点击圆上一点（网格 { $grid }，Esc 取消）
draw-status-rectangle-start = 绘制矩形：点击一个角点（网格 { $grid }，Esc 取消）
draw-status-ellipse-start = 绘制椭圆：点击其外接框的一个角点（网格 { $grid }，Esc 取消）
# The rectangle's size so far: along X, then along Y.
draw-status-rectangle = 绘制矩形 { $length } × { $width }：点击对角点（网格 { $grid }，Esc 取消）
draw-status-ellipse = 绘制椭圆 { $length } × { $width }：点击其外接框的对角点（网格 { $grid }，Esc 取消）
draw-status-polyline-start = 绘制折线（{ $count } 个点）：点击第一个点（网格 { $grid }，Esc 取消）
draw-status-polyline = 绘制折线（{ $count } 个点）：点击下一个点；回车或双击以开放方式结束，点击第一点闭合，Backspace 删除上一点（网格 { $grid }，Esc 取消）

# Why a click did nothing.
draw-no-size-circle = 圆将没有尺寸
draw-no-size-rectangle = 矩形将没有尺寸
draw-no-size-ellipse = 椭圆将没有尺寸
draw-polyline-too-short = 折线至少需要 2 个点
draw-arc-behind = 没有相切圆弧能到达正后方的点：请点击侧面位置，或切换为直线（L）

# The point the cursor snapped to, on contour #4.
draw-snap-end = #{ $contour } 的端点
draw-snap-centre = #{ $contour } 的圆心
draw-snap-middle = #{ $contour } 的中点
draw-snap-intersection = #{ $contour } 与 #{ $other } 的交点
draw-snap-intersection-self = #{ $contour } 上的交点
draw-snap-quadrant = #{ $contour } 的象限点
draw-snap-perpendicular = 垂直于 #{ $contour }
draw-snap-tangent = 相切于 #{ $contour }
draw-snap-nearest = 在 #{ $contour } 上

# A value typed while drawing that can't be used.
draw-entry-unreadable = 无法识别：请输入 x,y、@dx,dy、长度，或 长度<角度
draw-entry-needs-point = 需要第一个点：请输入 x,y
draw-entry-no-direction = 请把光标移离上一个点以给出方向
draw-status-arc-start = 绘制圆弧：点击其起点（网格 { $grid }，Esc 取消）
draw-status-arc-end = 绘制圆弧，弦长 { $length }：点击其终点（网格 { $grid }，Esc 取消）
draw-status-arc = 绘制半径 { $radius } 的圆弧：点击其经过的一点，或输入半径（网格 { $grid }，Esc 取消）
draw-status-slot-start = 绘制槽：点击一端的圆心（网格 { $grid }，Esc 取消）
draw-status-slot-end = 绘制两端相距 { $length } 的槽：点击另一端的圆心（网格 { $grid }，Esc 取消）
draw-status-slot = 绘制宽 { $width } 的槽：点击定宽，或直接输入（网格 { $grid }，Esc 取消）
draw-arc-on-a-line = 三点共线：请使用折线工具
draw-no-size-slot = 槽将没有长度或宽度
draw-entry-radius-too-small = 半径至少为两端距离的一半
draw-entry-no-side = 请把光标移到圆弧应弯向的一侧
draw-status-polygon-start = 绘制多边形：点击中心（网格 { $grid }，Esc 取消）
draw-status-polygon = 绘制半径 { $radius } 的多边形：点击一个角点（网格 { $grid }，Esc 取消）
# Editing drawn shapes (docs/specs/drawing-editing.md).
modify-offset-pick = 偏移：选中要偏移的图形（点击其一；Ctrl 追加），Esc 结束
modify-offset-status = 偏移 { $distance }（{ $side }）：点击，或输入距离（Alt：脱离网格；Esc 结束）
modify-offset-done = 已添加 { $count } 个 { $distance } 偏移。
modify-side-outside = 外侧
modify-side-inside = 内侧
modify-side-left = 向左
modify-side-right = 向右
modify-corners-round = 圆角
modify-corners-sharp = 尖角
modify-corners-hover = 圆角：精确的偏移距离，拐角处用圆弧过渡。尖角：边线延长至相交，呈框状。
modify-offset-count = 份数
modify-fillet-status = 圆角：点击一个角点（Shift+点击：其图形的所有角点），或先后点击两个图形，在两图形之间倒圆；负半径生成内弧；Esc 结束
modify-chamfer-status = 倒角：点击一个角点（Shift+点击：其图形的所有角点），或先后点击两条线，对它们之间切角；Esc 结束
modify-between-second = 现在点击第二个图形上要保留的部分；Esc 忘记第一个
modify-fillet-radius = 半径
modify-fillet-radius-hover = 0 使拐角恢复尖角。负值：内弧，即以拐角为圆心、按该尺寸的圆弧切去拐角（限两条直边之间）
modify-chamfer-distance = 距离
modify-trim-status = 修剪：点击绘制图形上要去除的部分；点击前会预先显示（Esc 结束）
modify-extend-status = 延伸：点击开放绘制图形的端点附近，延长至下一图形（Esc 结束）
modify-break-status = 打断：点击绘制图形上要断开的位置（Esc 结束）
modify-extend-closed = 闭合图形没有可延伸的端点
modify-combine-pick = 请先选中两个及以上闭合的绘制图形
modify-subtract-status = 差集：点击要被减去所选图形的图形（Esc 结束）
modify-construction-on = 之后绘制的图形为构造几何（按 K 关闭）。
modify-construction-off = 之后绘制的图形为普通图形。
modify-array-pick = 请先选中要复制的绘制图形
modify-array-status = 阵列：在“所选内容”中设置副本参数，然后点击“创建”（Esc 结束）
modify-polar-status = 环形阵列：点击中心，在“所选内容”中设置副本参数，然后点击“创建”（Esc 结束）
array-columns = 列数
array-rows = 行数
array-dx = 列间距
array-dy = 行间距
array-count = 数量
array-center = 中心
array-angle = 角度
array-angle-hover = 360° 时副本沿整圈均匀分布；小于 360° 时首尾位于该角度两端；负值为顺时针
array-step = 步距
array-step-hover = 相邻副本之间沿 X 和 Y 的距离
array-rotate = 旋转副本
array-create = 创建
arrange-align = 对齐
arrange-left = 左边对齐
arrange-centre = 横向中心对齐
arrange-right = 右边对齐
arrange-top = 顶边对齐
arrange-middle = 纵向中心对齐
arrange-bottom = 底边对齐
arrange-stock = 对齐到毛坯
arrange-stock-hover = 图形与毛坯的边或中线对齐，而不是彼此对齐
arrange-first-hover = 先选的图形保持不动，其余与其对齐
arrange-all-hover = 与所有图形的整体包围框对齐：未先选中单个图形
arrange-distribute = 均布
arrange-across = 横向等间距，最左和最右保持不动
arrange-up = 纵向等间距，最低和最高保持不动

# Draw > Frame… (docs/specs/shape-library.md §5)
modify-frame-status = 所选内容外边框：在“所选内容”中设置，然后点击“添加”（Esc 结束）
modify-frame-size-status = 按尺寸加边框：在“所选内容”中设置，或选中它要环绕的对象（Esc 结束）
frame-title = 边框
frame-around = 环绕所选内容，以其为中心。
frame-to-size = 按指定尺寸，以毛坯为中心。
frame-margin = 边距
frame-margin-hover = 从所选内容的包围框到最内一条边框线
frame-width = 宽度
frame-height = 高度
frame-corner = 角部
frame-corner-hover = 角部尺寸：圆角、缺口、台阶或倒角的大小，顶边或底边的抬升高度，匾额的鼓出量，绶带的 V 口
frame-corner-auto = 自动（{ $size }）
frame-corner-auto-hover = 自行设置；关闭时取短边的十分之一
frame-borders = 边框线
frame-gap = 间距
frame-gap-hover = 从轮廓到第一条边框线，以及边框线之间的距离
frame-layer = 图层
frame-border-layer = 边框线图层
frame-size = { $width } × { $height }
frame-add = 添加
frame-kind-rectangle = 矩形
frame-kind-rounded = 圆角
frame-kind-notched = 缺角：四角以四分之一圆内切
frame-kind-chamfered = 倒角
frame-kind-oval = 椭圆
frame-kind-arched = 拱顶
frame-kind-plaque = 匾额：短边外鼓
frame-kind-stepped = 台阶角：四角以方形内切
frame-kind-double-arch = 上下双拱
frame-kind-gable = 山墙顶：顶部成尖角
frame-kind-shield = 盾形
frame-kind-banner = 绶带：两端开 V 口
frame-kind-octagon = 八边形
# The rectangular frames' corners (docs/specs/sign-maker.md §5).
frame-corners = 角部
frame-corners-sharp = 尖角
frame-corners-round = 圆角
frame-corners-notch = 缺口
frame-corners-chamfer = 倒角
frame-corners-step = 台阶
frame-border-corners = 边框线角部
frame-border-corners-same = 随轮廓
frame-border-corners-hover = 边框线自身的角部，按同样间距；随轮廓：跟随外轮廓形状
frame-double = 双线
frame-double-hover = 每条边框为双凹槽，两槽之间有与槽等宽的凸棱
frame-border-width = 凹槽宽度
frame-border-width-hover = 边框凹槽在表面的宽度（V 刀在其切深处的宽度）。边距按其内边量取；0：量到线。
# A frame that follows what it goes round (docs/specs/sign-maker.md §4), under Selection.
frame-live-title = 边框
# $texts: how many texts it goes round; $others: how many pictures and other shapes.
frame-live-follows = { $texts ->
    [0] 随 { $others ->
        [0] 无图形
       *[other] { $others } 个图形
    }变化：图形变化时重绘。
    [one] 随其文字变化：文字内容、字体或字号变化时重绘。
   *[other] 随 { $texts } 段文字变化：文字变化时重绘。
}
frame-live-fixed = 按固定尺寸绘制。
frame-detach = 解除关联
frame-detach-hover = 把边框变为不随任何内容变化的普通图形。手工编辑其图形之一也有同样效果。
draw-status-rectangle-centre-start = 按中心绘制矩形：点击中心（网格 { $grid }，Esc 取消）
draw-status-ellipse-centre-start = 按中心绘制椭圆：点击中心（网格 { $grid }，Esc 取消）
draw-status-rectangle-centre = 绘制矩形 { $length } × { $width }：点击一个角点（网格 { $grid }，Esc 取消）
draw-status-rectangle-aligned-start = 绘制对齐矩形：点击一条边的端点（网格 { $grid }，Esc 取消）
draw-status-rectangle-aligned-edge = 绘制对齐矩形，边长 { $length }：点击该边的另一端（网格 { $grid }，Esc 取消）
draw-status-rectangle-aligned = 绘制对齐矩形 { $length } × { $width }：点击定宽，或直接输入（网格 { $grid }，Esc 取消）
draw-variant-rectangle-corners = 两角点
draw-variant-ellipse-corners = 两角点
draw-variant-rectangle-centre = 中心和角点
draw-variant-ellipse-centre = 中心和角点
draw-variant-rectangle-aligned = 对齐（三点）
draw-circle-on-a-line = 三点共线：没有圆能同时经过它们
draw-status-circle-two-start = 按两点绘制圆：点击直径的一端（网格 { $grid }，Esc 取消）
draw-status-circle-two = 绘制直径 { $diameter } 的圆：点击直径的另一端（网格 { $grid }，Esc 取消）
draw-status-circle-three-start = 按三点绘制圆：点击圆上第一点（网格 { $grid }，Esc 取消）
draw-status-circle-three-second = 按三点绘制圆：点击圆上第二点（网格 { $grid }，Esc 取消）
draw-status-circle-three = 绘制半径 { $radius } 的圆：点击圆上第三点（网格 { $grid }，Esc 取消）
draw-variant-circle-centre = 中心和半径
draw-variant-circle-two = 两点（直径）
draw-variant-circle-three = 三点
draw-no-size-arc = 圆弧将没有尺寸：请从起点绕行
draw-status-arc-centre-start = 按圆心绘制圆弧：点击圆心（网格 { $grid }，Esc 取消）
draw-status-arc-centre-radius = 绘制半径 { $radius } 的圆弧：点击其起点（网格 { $grid }，Esc 取消）
draw-status-arc-centre = 绘制半径 { $radius }、{ $angle }° 的圆弧：点击终点，或输入 <角度；反向绕行画另一侧（网格 { $grid }，Esc 取消）
draw-status-polygon-side-start = 按边绘制多边形：点击中心（网格 { $grid }，Esc 取消）
draw-status-polygon-side = 绘制对边距 { $flats } 的多边形：点击一条边的中点（网格 { $grid }，Esc 取消）
draw-status-polygon-edge-start = 沿边绘制多边形：点击一条边的端点（网格 { $grid }，Esc 取消）
draw-status-polygon-edge = 绘制边长 { $length } 的多边形：点击该边另一端；多边形位于该边左侧（网格 { $grid }，Esc 取消）
draw-variant-arc-three = 三点
draw-variant-arc-centre = 圆心、起点、终点
draw-variant-polygon-corner = 中心和角点
draw-variant-polygon-side = 中心和边中点
draw-variant-polygon-edge = 沿边
draw-status-spline-start = 绘制样条曲线（{ $count } 个点）：点击第一个点（网格 { $grid }，Esc 取消）
draw-status-spline = 绘制样条曲线（{ $count } 个点）：点击下一个点；曲线经过每个点。回车或双击以开放方式结束，点击第一点闭合，Backspace 删除上一点（网格 { $grid }，Esc 取消）
draw-spline-too-short = 样条曲线至少需要 2 个点
modify-mirror-pick = 镜像：点击要镜像的绘制图形（Ctrl 追加），然后点击镜像线（Esc 结束）
modify-mirror-first = 镜像：点击镜像线的第一点，或直接点击一条直线以其为镜像线（Esc 结束）
modify-mirror-second = 镜像：点击镜像线的第二点；Shift 限制为 15° 步进（Esc 结束）
modify-mirror-keep = 保留原图形
modify-mirror-keep-hover = 勾选：添加镜像副本，并把端点落在镜像线上的半边与其镜像合并为一个图形。不勾选：原地翻转图形
modify-scale-pick = 缩放：点击要缩放的对象（Ctrl 追加），然后点击两个点（Esc 结束）
modify-scale-first = 缩放：点击长度的第一个点；它保持不动（Esc 结束）
modify-scale-second = 缩放：点击长度的第二个点；Shift 限制为 15° 步进（Esc 返回）
modify-scale-third = 缩放：输入新长度并按回车，或点击距第一个点该距离的一点（Esc 返回）
modify-scale-done = 已缩放 ×{ $factor }。
draw-no-size-slot-arc = 弧形槽将没有宽度、宽度超过其半径允许值，或两端相接
draw-status-slot-arc-start = 绘制弧形槽：点击其圆弧的圆心（网格 { $grid }，Esc 取消）
draw-status-slot-arc-radius = 绘制半径 { $radius } 的弧形槽：点击其中线起点（网格 { $grid }，Esc 取消）
draw-status-slot-arc-end = 绘制半径 { $radius }、{ $angle }° 的弧形槽：点击其终点，或输入 <角度；反向绕行画另一侧（网格 { $grid }，Esc 取消）
draw-status-slot-arc = 绘制宽 { $width } 的弧形槽：点击定宽，或直接输入（网格 { $grid }，Esc 取消）
draw-variant-slot-straight = 直槽（两端点）
draw-variant-slot-arc = 弧形槽（圆心、两端、宽度）

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = 绘制折线（{ $count } 个点），接着上一边以半径 { $radius } 画弧：点击其终点；按 L 画直线，回车或双击以开放方式结束，点击第一点闭合，Backspace 删除上一点（网格 { $grid }，Esc 取消）
draw-status-polyline-arc-first = 绘制折线（{ $count } 个点）：画弧需要一段已有的边，所以第一段是直线（从某图形的端点起笔可与其相接）；点击下一个点（网格 { $grid }，Esc 取消）
