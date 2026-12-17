# The project's problems shown while editing: the Problems strip at the top of the
# properties panel, and the names of the fields they are about
# (crates/chipload-gui/src/app/problems.rs).

# The names of fields, put before a problem: "Feed: must be greater than 0, got 0".
# "Stock" is the material being machined.
problems-field-stock-x = 毛坯 X
problems-field-stock-y = 毛坯 Y
problems-field-thickness = 厚度
problems-field-max-overcut = 毛坯下最大切深
problems-field-safe-z = 安全高度 Z
# The machine's travel: how far its axes can move.
problems-field-travel = 行程
problems-field-copies = 实例
problems-field-part-name = 部件名称
problems-field-parts = 部件
problems-field-tool-diameter = 刀具直径
problems-field-spindle-speed = 主轴转速
problems-field-vbit-angle = V 刀角度
# A V-bit's tip diameter.
problems-field-tip = 刀尖直径
problems-field-feed = 进给
problems-field-plunge-feed = 下刀进给
problems-field-start-depth = 起始深度
problems-field-end-depth = 终止深度
problems-field-step-down = 每层切深
problems-field-stepover = 步距
problems-field-clearance = 超切量
problems-field-entry = 进刀方式
problems-field-ramp-angle = 斜坡角度
problems-field-lead = 引入/引出
problems-field-tool = 刀具
problems-field-part = 部件
# The side of the line a profile cuts on.
problems-field-side = 加工侧
# The shapes an operation cuts.
problems-field-geometry = 几何图形
problems-field-tabs = 连接桥
# $field: one of the names above; $problem: the problem's own words.
problems-with-field = { $field }：{ $problem }

# The heading of the Problems strip.
problems-count = { $count } 个问题
problems-updates-when-fixed = 问题解决后刀路会自动更新。
# Where a problem is: in operation 2, or in the job's settings.
problems-place-operation = 工序 { $number }
problems-place-job = 加工设置
# One line of the strip: $place is one of the two above.
problems-line = { $place } · { $problem }
problems-show-it-hover = 定位显示
