# The drawing canvas: its right-click menu, hover texts and notices (crates/chipload-gui/src/app/canvas.rs).

# The right-click menu. A ring's start: where a profile or pocket lap begins.
canvas-reset-start = 重置起点
canvas-reset-start-disabled-hover = 此环形刀路的起点由 Chipload 自行选择
canvas-turn-axis = ⟲ 旋转轴
# $id: the contour's number.
canvas-select-contour = 选中 #{ $id }
canvas-select-layer = 选中图层 { $layer }
canvas-select-similar = 选择相似
canvas-select-similar-hover = 任意图层上同直径的圆，或本图层上同尺寸的图形。Ctrl：追加选择
canvas-select-inside = 选择内部
canvas-select-inside-hover = 此图形内部的闭合图形：部件的挖槽和孔。Ctrl：追加选择
canvas-text-along = 沿此图形排布文字
canvas-text-along-hover = 把选中的文字沿选中的图形排布，各保持原位置；图形变化时字形随之跟随
canvas-text-along-new = 沿此图形新建文字
canvas-text-along-new-hover = 在选中图形的中段新建文字；图形变化时字形随之跟随（选中图形后按 T 也可）
canvas-right-click-hint = 右键轮廓可选中其图层。

# Hovering a ring's start marker.
canvas-start-moved-hover = 此环形刀路的起点：沿环拖动；右键重置
canvas-start-hover = 此环形刀路的起点：沿环拖动即可移动
canvas-tab-hover = 连接桥：沿环拖动；右键可移除，或把本环的连接桥均匀分布
canvas-tab-hover-placed = 手工放置的连接桥：沿环拖动；右键可移除，或把本环的连接桥均匀分布
# A dropped tab or ring start that the planner refuses goes back; $reason says why.
canvas-drop-refused = 未移动：{ $reason }
canvas-tab-remove = 移除连接桥
canvas-tab-even = 重新分布本环的连接桥
canvas-tab-add = 在此添加连接桥
canvas-corner-hover = 拐角 { $at }，{ $angle }°：{ $gets }。点击可单独设置
canvas-corner-hover-own = 拐角 { $at }，{ $angle }°：{ $gets }（已单独设置）。点击可更改
canvas-corner-hover-unreached = 拐角 { $at }，{ $angle }°：{ $gets }，但刀具无法伸入，仍保持圆角。点击可设置
canvas-corner-as-operation = 随工序设置（{ $gets }）
canvas-corner-round = 圆角
canvas-corner-dogbone = 狗骨让位
canvas-corner-tbone-longer = T 形让位（沿较长边）
canvas-corner-tbone-shorter = T 形让位（沿较短边）
canvas-corner-gets-round = 圆角
canvas-corner-gets-dogbone = 狗骨让位
canvas-corner-gets-tbone-longer = T 形让位（沿较长边）
canvas-corner-gets-tbone-shorter = T 形让位（沿较短边）

# Hovering plunges: "Operation 2 (Pocket 1): plunges 3, 13, 23 of 30". $operation is the
# operation's label, $numbers the list of plunge numbers, $total how many it has.
canvas-plunges = { $operation }：{ $count } 处下刀 { $numbers }（共 { $total } 次）
canvas-rejected-toolpath = 已拒绝的刀路

# The notice at the canvas's top.
canvas-updating-toolpath = 正在更新刀路…
canvas-toolpath-out-of-date = 刀路已过期
# A button: generate the toolpath again.
canvas-generate = 生成
canvas-generate-hover = 项目在上次生成后已更改（F5）
canvas-updating-simulation = 正在更新仿真…

# The legend in the bottom left corner.
canvas-legend = 图例
canvas-legend-hover = 画布上各显示内容的含义
canvas-show-toolpath = 显示刀路
canvas-show-toolpath-hover = 隐藏刀路以查看图纸或仿真毛坯

## The Compass (docs/specs/compass.md).
compass-menu-item = 罗盘
compass-hover = 沿箭头移动，用圆环旋转，拖动中心吸附到某点；右键拖动可复制或阵列；按 Space 解锁以便摆放
compass-select-first = 请先选中绘制的图形、组合、图片、文字、3D 模型或整个图纸，然后按 Q
compass-unlocked = 罗盘已解锁：拖动到位，按 Space 锁定
compass-locked = 罗盘已锁定：拖动即移动所选内容
compass-typed-unreadable = 无法识别：请输入长度、角度（度），或 ΔX 和 ΔY
compass-move-here = 移动到此处
compass-turn-here = 旋转到此处
compass-copy-here = 复制到此处
compass-linear-array = 线性阵列…
compass-circular-array = 环形阵列…
compass-copies-drawn-only = 只能复制绘制的图形
compass-status = 罗盘：拖动箭头、圆环或中心；右键拖动复制；按 Space 解锁；按 Q 或 Esc 隐藏
compass-status-arrow = 拖动沿此箭头移动；双击输入距离；右键拖动可复制或做线性阵列；右键点击可移动到某点
compass-status-ring = 拖动绕中心以 15° 步进旋转（Alt：0.1°）；双击输入角度；右键拖动做环形阵列
compass-status-centre = 拖动自由移动，中心吸附到点；双击输入 ΔX 和 ΔY；右键点击可移动到某点
compass-status-place = 拖动把罗盘放到某个点上；按 Space 锁定
compass-status-aim = 拖动旋转罗盘坐标轴，或让某轴沿一条线摆放；按 Space 锁定
compass-to-point = 到某点
compass-to-point-hover = 接下来点击一个点：所选内容移动到该处（吸附与拖动时相同）
compass-to-centre = 到图形中心
compass-to-centre-hover = 接下来点击一个图形：所选内容移动到其中心（圆或圆弧的圆心，否则为其包围框中心）
compass-no-centre-here = 该处没有图形：请点击一个图形以移动到其中心（Esc 取消）
compass-status-pick-point = 点击目标点以移动所选内容（Alt：不吸附；Esc 取消）
compass-status-pick-point-axis = 点击一个点：所选内容沿箭头移动到该处（Alt：不吸附；Esc 取消）
compass-status-pick-centre = 点击一个图形：所选内容移动到其中心（Esc 取消）
compass-status-pick-centre-axis = 点击一个图形：所选内容沿箭头移动到其中心（Esc 取消）
compass-value-distance = 距离
compass-value-angle = 角度
compass-value-delta = ΔX ΔY
# A part cut elsewhere than drawn: the label on the dashed box round its shapes
# (docs/specs/part-placement.md §4).
canvas-tab-drawing = 图纸
canvas-tab-drawing-hover = 所有部件的图形及其绘制位置：在此绘制和修改。
canvas-tab-setup-hover = 其板材及板上的实例，即加工位置：在此放置、旋转和排样。
canvas-tab-add-hover = 添加一个装夹：再一块板材
canvas-tab-back = { $name }（背面）
