# The user's library in the Browser and in Properties (crates/chipload-gui/src/app/library_view.rs).

# Buttons in a library folder's menu and properties.
library-view-new-tool = 新建刀具
library-view-new-machine = 新建机床
library-view-import = 导入…
library-view-export = 导出…

# The Browser's Library: what is kept on this computer, not in the project.
library-view-this-computer = 库
library-view-this-computer-hover = 你的刀具、机床、材料、样式和后处理器，保存在本电脑上，供所有项目使用。项目会保存其所用内容的副本，因此一年后或在别的电脑上加工结果一致。
library-view-preferences = 首选项
library-view-preferences-hover = 工艺单、刀路自动更新、配色主题
library-view-no-settings-folder = 没有设置文件夹
# $var is the name of an environment variable.
library-view-no-settings-folder-hover = 设置 { $var } 可保留库
library-view-tools = 刀具
library-view-tools-hover = 你的刀具库：把刀具拖到项目的“刀具”上即可使用
library-view-machines = 机床
library-view-machines-hover = 你的机床档案：新项目的初始值来源
library-view-tool-hover = 点击编辑；拖到项目的“刀具”上或右键即可使用

# Commands on a library tool or machine profile.
library-view-add-to-project = 添加到项目
library-view-add-to-project-hover = 复制到项目中，成为项目自己的刀具
library-view-use-in-project = 在本项目使用
library-view-use-in-project-hover = 把其数值复制到项目的机床（Ctrl+Z 可撤销）
library-view-entry-disabled-hover = 请先打开项目，并先保存或还原更改
# A button: make this entry the one new projects start with.
library-view-make-default = 设为默认
library-view-make-default-hover = 新项目以此开始
library-view-delete-hover = 从库中移除；项目保留其副本
library-view-save-hover = 把更改写入你的库
library-view-revert = 还原
library-view-revert-hover = 放弃更改
library-view-not-saved = 未保存

library-view-tool-library = 刀具库
library-view-tool-library-about = 项目保存其所用每把刀具的副本。点击“库”下的刀具可编辑；拖到项目的“刀具”上或右键即可使用。
library-view-machines-about = 项目保存其机床数值的副本。右键档案可在本项目使用；默认档案是新项目的起点。
library-view-tool-count = 库中共 { $count } 把刀具。
library-view-machine-count = 库中共 { $count } 台机床。

library-view-library-tool = 库刀具
library-view-tool-gone = 此刀具已不在你的库中。
library-view-machine-profile = 机床档案
library-view-profile-gone = 此档案已不在你的库中。
library-view-entry-about = 保存在你的库中，对所有项目生效。按“保存”后更改才会保留。
# $tools lists the project's tools, like "T1, T3".
library-view-project-copies = 本项目持有副本：{ $tools }
library-view-project-machine = 本项目的机床源自此档案。

library-view-deleted = 已从库中删除“{ $name }”；项目保留其副本
library-view-saved = 已保存到你的库

# Notes at the right end of a library entry's row in the Browser.
library-view-note-default = 默认
library-view-note-unsaved = 未保存
library-view-project-tool-differs = 本项目的 T{ $tool } 与库不一致：{ $changes }
library-view-update-in-project = 在本项目中更新
library-view-update-in-project-hover = 将这些数值写入项目的刀具，作为一步撤销操作
