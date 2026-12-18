# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = 路径 S{ $id }
shape-form-title-circle = 圆 S{ $id }
shape-form-title-rectangle = 矩形 S{ $id }
shape-form-title-polyline = 折线 S{ $id }

# The drawing layer the shape is on.
shape-form-layer = 图层
shape-form-radius = 半径
shape-form-length = 长度 (X)
shape-form-width = 宽度 (Y)
shape-form-angle = 角度
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = 闭合
shape-form-closed-checkbox = 回到第一个点
shape-form-start-direction = 起点方向
shape-form-end-direction = 终点方向
shape-form-direction-automatic = 自动
shape-form-direction-set = 设定
shape-form-direction-set-hover = 为该端点指定方向，从当前方向开始（度，0 = +X，逆时针）
shape-form-direction-auto = 自动
shape-form-direction-auto-hover = 恢复为端部曲线段给出的方向
shape-form-direction-along = 沿相接图形
shape-form-direction-along-hover = 平滑延续在此点结束的直线、圆弧、折线或样条曲线，无折角
shape-form-directions-dropped = 闭合后样条曲线没有端点：其端点方向已移除
# Del is the keyboard key.
shape-form-delete = 删除图形（Del）
shape-form-delete-hover = 使用它的工序会被标记，直到重新为其选择几何图形

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = 在画布上：拖动方块移动点（Shift：15° 步进）· Ctrl+点击方块可多选，再拖动其中一个可一起移动 · 拖动一条线（或其圆形中部手柄）移动该线段 · Ctrl+拖动在该处插入新点 · Shift+拖动把线段弯成圆弧（鼓凸）· 周围的虚线框用于移动、旋转和缩放 · Alt：不吸附

shape-form-corner-radius = 圆角半径
shape-form-corner-radius-hover = 四个角全部倒圆；最大为短边的一半。负值：内弧，每个角以角点为圆心用圆弧切去
# A button that sets the corner radius back to 0.
shape-form-reset = 重置
shape-form-sharp-corners = 直角
# The centre point of a circle or rectangle.
shape-form-centre = 中心

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = 鼓凸
shape-form-bulge-hover = 到下一个点的线段的弯曲程度：0 为直线，1 为半圆（逆时针），-1 为顺时针
shape-form-insert-point = 在此点后插入一个点
shape-form-delete-point = 删除此点

# An imported shape (from a DXF) can't be edited.
shape-form-imported = 图形 S{ $id }（导入，只读）
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = 图层 { $layer }，{ $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = 实体
shape-form-position = 位置
shape-form-position-hover = 其包围框上所选的参考点（初始为左下角）；输入数值会把它移动到该处
shape-form-relative = 相对
shape-form-relative-hover = 勾选：输入的数字按该偏移量移动所选内容。不勾选：把包围框上的参考点定位到该处
shape-form-anchor-hover = 点击所选内容包围框上的一个点：角点、边的中点或中心。X 和 Y 即该点的坐标
shape-form-size = 尺寸
shape-form-size-hover = 其包围框的宽和高；输入其一将以包围框中心为基准缩放
shape-form-keep-proportions = 保持比例
shape-form-keep-proportions-hover = 勾选：修改宽或高时等比缩放。不勾选：单向拉伸；圆将变成椭圆，圆弧变成拟合拉伸曲线的折线，圆角半径保持不变
shape-form-keep-sides-hover = 勾选：改长度时宽度按比例联动，改宽度时长度按比例联动
shape-form-turn = 旋转
shape-form-turn-ccw-hover = 以包围框中心为轴逆时针旋转 90°
shape-form-turn-cw-hover = 以包围框中心为轴顺时针旋转 90°
shape-form-turn-by = 角度{" "}
shape-form-turn-by-hover = 输入角度并按回车旋转（逆时针；负值为顺时针）
shape-form-name = 名称
shape-form-name-hover = 在浏览器中的名称；留空则按编号显示
shape-form-title-slot = 槽 S{ $id }
shape-form-title-polygon = 多边形 S{ $id }
shape-form-sides = 边数
shape-form-polygon-radius = 半径
shape-form-polygon-radius-hover = 从中心到角点的距离
shape-form-across-flats = 对边距
shape-form-across-flats-hover = 一条边到对边的距离（中心到边中点距离的两倍）；修改它会联动改变半径
shape-form-title-star = 星形 S{ $id }
shape-form-star = 星形
shape-form-star-checkbox = 角点之间为内凹角
shape-form-star-hover = 星形：每两个角点之间有一个内凹角。取消勾选则为相同角点数的正多边形
shape-form-points = 角点数
shape-form-inner = 内半径
shape-form-inner-hover = 内凹角点到中心的距离；小于半径
shape-form-ratio = 比例
shape-form-ratio-hover = 内半径占半径的比例：0.382 即经典五角星。修改半径时比例保持不变
shape-form-polygon-angle = 角度
shape-form-polygon-angle-hover = 第一个角点指向的方向，自 +X 逆时针计量
shape-form-title-spline = 样条曲线 S{ $id }
shape-form-title-ellipse = 椭圆 S{ $id }
shape-form-corner-radius-column = 半径
shape-form-corner-radius-column-hover = 在角点处用与两边相切的圆弧倒圆；点仍留在尖角位置。0：保持尖角。负值：内弧，即以角点为圆心、按该尺寸的圆弧切去拐角（限两条直边之间）
shape-form-corner-radius-none = 此处没有可倒圆的角：两边平滑相接，或共线直行/直回
shape-form-corners = 角点
shape-form-each-corner = 逐角点设置
shape-form-each-corner-hover = 勾选：为每个角点单独设半径，从第一个点起逆时针编号（矩形的：从 0° 绘制时的左下角起）。不勾选：所有角点用同一个半径
