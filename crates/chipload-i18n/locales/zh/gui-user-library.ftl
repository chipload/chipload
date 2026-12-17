# The library rows of a project tool and the machine, and copying values into and out of the project (crates/chipload-gui/src/app/user_library.rs).

# The user's library of tools and machine profiles, kept on this computer.
user-library-profile = 机床档案
user-library-tool = 库刀具
user-library-same = 与库中一致
user-library-differs = 与库中不同：{ $changes }
user-library-more-hover = 另存为新条目，或在库中查看
user-library-use-profile = 使用档案…
user-library-use-tool = 使用库刀具…
user-library-save-to-library = 保存到库
user-library-save-to-library-named = 保存到库…
user-library-save-to-library-hover = 把这些数值复制到你的库中，供其他项目使用
user-library-save-to-linked-profile-hover = 把这些数值写入其关联的机床档案，供其他项目使用
user-library-save-to-linked-tool-hover = 把这些数值写入其关联的库刀具，供其他项目使用
user-library-save-as-new = 另存为新条目…
user-library-save-as-new-hover = 以另一个名称把这些数值保存在你的库中
user-library-update-from-library = 从库更新
user-library-update-from-library-hover = 把库中的数值复制到项目（Ctrl+Z 可撤销）
user-library-show-in-library = 在库中显示
user-library-show-in-library-hover = 在浏览器的“库”下打开它
# $var is the name of an environment variable.
user-library-no-settings-folder-set = 未找到设置文件夹；请设置 { $var }
user-library-no-settings-folder-use = 未找到设置文件夹；请设置 { $var } 以使用库。
user-library-no-settings-folder = 没有设置文件夹
user-library-kept-in = 保存在 { $path }

user-library-name = 名称
# The tool's number (T1, T2, …) in a project.
user-library-tool-number = 刀号
user-library-tool-number-hover = 在刀号空闲的项目中，它取得的编号
user-library-plunge-feed = 下刀进给
user-library-stepover = 步距
user-library-safe-z = 安全高度 Z
user-library-max-overcut = 毛坯下最大切深
user-library-max-overcut-hover = 切削允许低于毛坯多深（切入垫板）

user-library-settings-not-saved = 设置未保存：{ $error }
user-library-recent-gone = { $path } 已不存在；已从最近列表中移除。
# Followed by the reason on the next line.
user-library-post-named = 后处理器“{ $name }”：
user-library-post-chosen = 后处理器：{ $name }
user-library-no-machine-profile = 不存在名为“{ $name }”的机床档案。
user-library-no-library-tool = 不存在名为“{ $name }”的库刀具。
user-library-no-project-tool = 项目中没有刀具 { $id }。
user-library-machine-profile-named = 机床档案“{ $name }”
user-library-library-tool-named = 库刀具“{ $name }”
# $what is user-library-machine-profile-named or user-library-library-tool-named.
user-library-no-values-changed-status = { $what }：没有数值变化
user-library-values-changed-status = { $what }：{ $count } 个数值已更改
user-library-changes-heading = { $what }：
user-library-no-values-changed = 没有数值变化

user-library-profile-gone = 它来源的机床档案已不在你的库中。
user-library-library-tool-gone = 它来源的库刀具已不在你的库中。
user-library-no-tool-to-save = 项目中没有可保存的刀具。
# Followed by the reason on the next line.
user-library-not-saved = 未保存到库：
user-library-saved = 已将“{ $name }”保存到你的库

# Dialog titles.
user-library-save-machine-title = 保存机床档案
user-library-save-tool-title = 保存刀具到库
user-library-name-in-library = 库中的名称：
user-library-replaces = 将替换库中的“{ $name }”。
# Buttons.
user-library-replace = 替换

user-library-tool-exists = 已存在名为“{ $name }”的刀具。
user-library-machine-exists = 已存在名为“{ $name }”的机床。
# The names a new library entry gets ("New tool 2" if taken).
user-library-new-tool = 新刀具
user-library-new-machine = 新机床
user-library-cutting-data = 切削数据
user-library-cutting-data-hover = 这把刀具的专属参数，每种材料一行。未选材料时用“任意材料”，或刀具没有对应材料的行时也用它。选择材料、更换刀具或添加工序时自动填入；从不会自行改动已存在的工序。
user-library-any-material = 任意材料
user-library-material-gone = （此材料已不在你的库中）
user-library-row-summary = 开槽 { $slot_feed } / { $slot_step_down } · 清料 { $feed } / { $step_down } × { $stepover }
user-library-row-speed = 主轴转速
user-library-row-speed-hover = 这组参数对应的转速。为整个装夹选择材料时，刀具转速将设为该值
user-library-row-own-speed = 刀具自身
user-library-slot-feed = 开槽进给
user-library-slot-step-down = 开槽每层切深
user-library-slot-hover = 全宽切削：轮廓、沿路径、V 型雕刻、镗孔、挖槽的第一圈
user-library-clearing-feed = 清料进给
user-library-clearing-step-down = 清料每层切深
user-library-clearing-hover = 按步距切削：挖槽的环形圈、表面铣
user-library-add-material = 添加材料…
user-library-remove-row = 移除
user-library-remove-row-hover = 从刀具上移除此材料的参数
user-library-tools-updated = 已从库更新：
user-library-tool-updated = T{ $tool }：{ $changes }
user-library-tool-differs = T{ $tool }：你的库刀具“{ $name }”参数不同：{ $changes }
user-library-update-all = 全部从库更新
user-library-update-all-hover = 每把与库刀具不一致的项目刀具都采用库中数值；来自装夹材料的转速保持不变。作为一步撤销操作
user-library-update-all-none = 所有来自库的刀具都与库一致
