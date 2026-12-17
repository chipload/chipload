# The Browser: the project as one tree of folders and rows (crates/chipload-gui/src/app/browser.rs).

# The panel's caption, shown in capitals.
browser-caption = 浏览器
browser-no-project = 没有打开的项目。
browser-new-project = 新建项目

# A row's eye (shown on the canvas or not) and tick (cut or not).
browser-eye-hide-hover = 在画布上隐藏；仍会被加工
browser-eye-show-hover = 已在画布上隐藏（仍会被加工）：显示它
browser-tick-on-hover = 会加工：取消勾选可将其排除出程序
browser-tick-off-hover = 不加工：勾选后参与加工

# A project tool's link to the user's tool library, at its row's right end ($name: the
# library tool's name).
browser-link-changed = { $name }（已更改）
browser-link-missing = （不在库中）

# The kinds of operation, and what a new one of each does.
browser-profile = 轮廓
browser-profile-hover = 为所选轮廓添加轮廓加工工序
browser-pocket = 挖槽
browser-pocket-hover = 为所选轮廓添加挖槽工序
browser-vcarve = V 型雕刻
browser-vcarve-hover = V 刀沿所选闭合轮廓的中心线走刀，切深以切宽恰达图形边缘为准
browser-follow-path = 沿路径
browser-follow-path-hover = 刀具沿所选图形的线条走刀（开放或闭合均可）：刻字、开槽和划线
browser-chamfer = 倒角
browser-chamfer-hover = 用 V 刀削掉所选闭合图形的上边缘，宽度由你设定
browser-holes = 钻孔
browser-holes-hover = 所选的圆：用钻头钻孔，或用立铣刀螺旋镗孔
browser-surface = 表面铣
browser-relief = 浮雕
browser-relief-hover = 3D 模型按平行走刀从顶面向下雕刻，每个点切到刀具不切入模型的最低处。范围在所选模型的轮廓内，或第一个模型的轮廓内
browser-relief-needs-model = 请先添加 3D 模型（文件 > 添加 3D 模型…）
browser-surface-hover = 用宽立铣刀把整个毛坯铣平：平整垫板或铣平毛坯表面。无需选择图形

# Job settings and Tools.
browser-job-settings = 机床
browser-job-settings-hover = 机床设置：后处理器、G 代码单位、安全高度、行程和换刀方式，所有装夹共用
browser-stock = 毛坯
browser-stock-hover = 本装夹加工的板材：厚度、尺寸和材料。点击设置。
browser-work-zero = 工件零点
browser-from-front = 来自 { $front }
browser-stock-locked-hover = { $front } 的板材翻面后的状态：在其毛坯中设置，此处跟随显示
browser-work-zero-locked-hover = { $front } 的工件零点，跨翻转轴镜像：在该面设置，此处跟随显示，不会自行移动
browser-work-zero-hover = G 代码的 X0 Y0 Z0 位置。点击设置，或选中后在视图中拖动。
browser-job-settings-problems-hover = 机床、后处理器、单位和行程。{ $count ->
        [0] 无问题
       *[other] { $count } 个问题
    }
browser-tools = 刀具
browser-tools-hover = 项目的刀具：点击查看全部并添加

# Parts: groups of operations, each cut with its instances before the next.
browser-setups = 装夹
browser-setups-hover = 项目依次加工的各块板材：每块有自己的程序、毛坯和工件零点。点击一个设为当前装夹
browser-add-setup = 添加装夹
browser-add-setup-hover = 再一块板材：有自己的毛坯、工件零点和部件，作为独立程序加工
browser-add-back-side = 添加背面
browser-add-back-side-hover = 新装夹 = 本板材翻面，并有自己的部件。背面按从正面透过板材看的方向绘制：其切削会自动镜像
browser-setup-no-dowels-hover = 需要定位销复位，但正面还没有销孔：请在其表单中添加
browser-setup-parts = { $count } 个部件
browser-setup-active-hover = 当前装夹：全彩显示、仿真和生成。点击查看其板材；其工件零点在下方
browser-setup-hover = 点击设为当前装夹：显示、仿真和生成它
browser-move-to-setup = 移到装夹
browser-place-on-setup = 放置到装夹
browser-place-on-setup-hover = 在此装夹的板材上按部件绘制位置新建一个实例
browser-part-not-placed = 未放置
browser-instance-of = { $part } #{ $number }
browser-parts = 部件
browser-parts-hover = 每个部件及其工序。其实例位于加工它们的装夹之下：把部件拖到装夹上即可放置
browser-export-setup = 导出此装夹的 G 代码…
browser-export-setup-hover = 其程序和工艺单，多个时命名为 -S1、-S2；它会成为当前装夹，若未显示会先规划
browser-new-part = 新建部件
# At a part row's right end: the part new operations go into.
browser-part-active = 当前
browser-part-active-hover = 当前部件：新工序加入此处。点击查看属性和实例；右键查看更多
browser-part-mirrored = 已镜像
browser-add-instance = 添加实例
browser-add-instance-hover = 在其切削内容旁再次放置部件，保持关联：修改部件，实例随之更新。拖动可移动，拖动圆形手柄可旋转。
browser-add-mirrored-instance = 添加镜像实例
browser-add-mirrored-instance-hover = 同上，但左右镜像：箱体的另一侧。仍按顺铣加工。
browser-instance-hover = 再次放置的部件：相同的图形和工序，被移动、旋转或镜像。点击修改，或点击视图中的虚影。
browser-instance-mirror = 镜像
browser-instance-turn = 左转 90°
browser-instance-turn-right = 右转 90°
browser-instance-duplicate = 创建副本
browser-instance-duplicate-hover = 在其他实例旁新建一个副本，继承其旋转和镜像。也可在画布上 Ctrl+拖动该实例，或 Ctrl+C 后 Ctrl+V。
browser-instance-off = 不加工
browser-instance-on = 加工
browser-instance-reset = 重置到绘制位置
browser-instance-reset-hover = 回到部件绘制位置，不旋转；镜像状态和是否加工保持不变。
browser-instance-reset-disabled-hover = 已在部件的绘制位置
browser-instance-remove = 移除
browser-face-board = 铣整板表面…
browser-face-board-hover = 整块板材的表面铣，排在本装夹首位，无论部件和实例如何都只加工一次：平整垫板或铣平毛坯。部件范围的表面铣用其选中轮廓新建 Surface 工序
browser-surface-needs-shapes = 请先选中部件的轮廓。整块板材属于装夹：右键装夹，选择“铣整板表面…”
app-face-board-failed = 无法铣整板表面
browser-place-part = 放置…
browser-place-part-hover = 选择部件的加工位置：出现虚影供移动和旋转（拖动它、其圆形手柄，或按 Q 用罗盘）；图形留在绘制位置
browser-reset-placement = 重置放置
browser-reset-placement-hover = 恢复在图形绘制位置加工部件
browser-part-hover = 点击查看属性和实例；双击设为当前部件；右键查看更多
browser-part-drag-hover = 拖到某个装夹上即可在该处加工；按住 Ctrl（⌘）可同时放到多个装夹
# A verb: make this the active part.
browser-activate = 设为当前
browser-activate-hover = 新工序加入当前部件
browser-export-part = 导出此部件的 G 代码…
browser-export-part-hover = 只写此部件的 G 代码，如同其他部件全部停用；若开启了相应设置，也生成其工艺单。
browser-new-operation = 新建工序
browser-select-shapes-first = 请先选中图形
browser-move-up = 上移
browser-move-down = 下移
# $count: the part's operations.
browser-delete-part = { $count ->
        [0] 删除部件
       *[other] 删除部件及其 { $count } 个工序
    }
browser-delete-part-disabled-hover = 项目至少需要一个部件
browser-part-empty-active = 选中图形，然后添加工序
browser-part-empty = 没有工序：把工序拖到这里

# An operation's row and its right-click menu.
browser-no-name = （无名称）
# $count: contours the operation cuts that are hidden on the canvas.
browser-op-hidden = { $count } 个已隐藏
browser-duplicate = 创建副本
browser-add-rest-pass = 添加残料精修
# A tool for a rest pass: $tool the project tool's number, $size its diameter.
browser-rest-project-tool = T{ $tool } · { $size } 立铣刀
browser-rest-library-tool = { $name } · { $size } 立铣刀
browser-from-library = 从你的刀具库
browser-copied-into-project-hover = 已复制到项目的“刀具”中
browser-add-rest-pass-hover = 一把更小的刀具，只清除本挖槽刀具留下的余料，范围和深度与挖槽相同。它跟随挖槽，在与挖槽相邻且同刀具的挖槽之后加工
browser-make-rest-pass = 设为工序 { $number } 的残料精修
browser-make-rest-pass-hover = 它复制该挖槽：作为其残料精修跟随它，在与该挖槽相邻且同刀具的挖槽之后加工
browser-delete = 删除

# A rest pass's row. "Rest": a rest pass, a smaller tool after the pocket's own.
browser-rest = 残料
browser-rest-pass-hover = 残料精修：清除前一刀具留下的余料，范围和深度与其挖槽相同，在与该挖槽相邻且同刀具的挖槽之后加工
browser-add-floor-pass = 添加槽底精修
browser-add-floor-pass-hover = 一把立铣刀，清除本 V 型雕刻中笔画过宽而雕不到的槽底地面，范围和深度与 V 雕相同。它在 V 雕之前加工
browser-floor = 槽底
browser-floor-pass-hover = 槽底精修：立铣刀先清其 V 雕槽壁之间的底面；V 刀再清理它够不到的地方
browser-remove = 移除

# An operation row's hover text: its lines.
browser-op-rest-after = 在 T{ $tool } 之后进行残料精修
browser-op-not-cut = 不加工（已取消勾选）
browser-op-hidden-hover = 加工 { $count } 个隐藏轮廓：在“图纸”中显示它们才能看到
browser-op-drag-hover = 拖动可重新排序；右键查看更多

# Properties: what is selected on the canvas.
browser-selection = 所选内容
browser-copy-as-selector = 复制为选择器
browser-copy-as-selector-hover = 把所选内容存为 JSON，供项目文件中的工序使用

# A thin line between operation rows where the tool changes; $tool the new tool's number.
browser-tool-change = 换刀 → T{ $tool }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
browser-add-roughing = 添加粗加工
browser-add-roughing-hover = 一把立铣刀或普通球头刀，先分层去除材料，为浮雕留出余量
browser-add-smoothing-needs-roughing = 平滑须跟随粗加工：请先添加粗加工
browser-roughing = 粗加工
browser-roughing-hover = 粗加工：浮雕前分层去除材料，在模型上留出余量
browser-smoothing = 平滑
browser-smoothing-hover = 平滑工序：粗加工后沿表面再走一遍，去除粗加工在坡面上留下的台阶
browser-flute = 凹槽
browser-flute-hover = 沿所选开放图形加工的凹槽，两端斜坡切入切出
browser-pattern = 填充
browser-pattern-hover = 在所选闭合图形内雕刻直线、交叉线、环形或波浪形凹槽
browser-prism = 棱字
browser-prism-hover = 把所选闭合图形保留为屋顶状，沿其中心有一条尖棱，用 V 刀加工
browser-moulding = 线脚
browser-moulding-hover = 一种截面轮廓（内弧、S 形、珠边…）沿所选路径扫掠
browser-instance-too-large-hover = 大于空板材：没有板材放得下，因此上次排样把它停用了。请加大板材、允许其旋转，或把它改小。
