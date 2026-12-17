# The new project dialog (crates/chipload-gui/src/app/new_project.rs, docs/specs/new-project-dialog.md).

new-project-title = 新建项目
new-project-material = 材料
new-project-material-none = 无
new-project-thickness = 厚度
# The board: fitted round the drawing with a margin, or a size.
new-project-board = 板材
new-project-fit = 适配图纸，页边距
new-project-size = 尺寸
new-project-z-zero = Z 零点
new-project-z-zero-hover = 机床 Z0 设在哪里：板材顶面，或其下方的垫板
new-project-z-top = 板材顶面
new-project-z-spoilboard = 垫板
new-project-machine = 机床
new-project-machine-none = Chipload 默认设置（你的库中没有机床）
# Under the machine: its post-processor, G-code units (mm or inch) and how tools are changed.
new-project-machine-summary = { $post } · { $units } · { $change }
new-project-tools = 刀具
new-project-search = 搜索
# Under the tool list: how many are ticked and their numbers ("T1, T2").
new-project-tools-count = { $count ->
    [0] 未选刀具：生成前请先添加
   *[other] { $count } 把刀具：{ $list }
}
new-project-no-library-tools = 你的刀具库是空的：项目将以一把 6 mm 立铣刀开始。请在“库 > 刀具”中添加你的刀具。
new-project-create = 创建
