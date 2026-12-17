# The Browser's Library (post-processors) and Preferences (crates/chipload-gui/src/app/computer.rs).

computer-posts = 后处理器
computer-posts-hover = 把刀路转换为机床 G 代码的程序：内置的和你的
# Notes at the right end of a post's row in the Browser.
computer-post-built-in = 内置
computer-post-yours = 自有
computer-post-this-project = 本项目

computer-preferences = 首选项
computer-preferences-about = 对这台电脑上的所有项目生效。
computer-settings-folder = 设置文件夹
# $var is the name of an environment variable.
computer-settings-folder-none = 无：设置 { $var } 可保存设置和库
computer-setup-sheet = 工艺单
computer-setup-sheet-hover = 随导出文件一起生成的 HTML 页面，供操作者查看：毛坯、零点、刀具顺序、工序、时间与警告
computer-setup-sheet-write = 随 G 代码一起生成
computer-toolpath = 刀路
computer-toolpath-auto = 自动更新（“视图”菜单中也有）
computer-toolpath-auto-hover = 每次更改半秒后自动生成
computer-units = 单位
computer-units-hover = 长度和进给的显示与输入单位。项目内部始终用 mm；G 代码的单位由机床设置（“机床”）决定
computer-theme = 配色主题
computer-theme-system = 跟随系统
computer-theme-light = 浅色
computer-theme-dark = 深色

computer-posts-count = 内置 { $builtin } 个，自有 { $yours } 个。
computer-posts-folder = 自有后处理器放在 { $folder }
computer-posts-no-folder = 没有设置文件夹，因此只有内置后处理器。
# NAME.toml is a file name: keep it as it is.
computer-posts-about = 自有后处理器由两个文件组成：保存设置的 NAME.toml，以及它所指定的模板。建议从内置后处理器复制一份改起；指南的“后处理器”页有详细说明。
computer-posts-reload = 重新读取文件夹
computer-posts-reload-hover = 添加或修改后处理器文件之后使用

computer-post = 后处理器
computer-post-gone = 此后处理器已不存在。
computer-post-unusable = 无法使用：{ $error }
computer-post-use = 在本项目使用
computer-post-use-hover = 设为本项目的后处理器
computer-post-use-copy-hover = 设为本项目的后处理器：副本会存入项目
computer-post-in-use = 项目正在使用
computer-post-no-project = 请先打开项目
computer-orbit = 3D 视图
