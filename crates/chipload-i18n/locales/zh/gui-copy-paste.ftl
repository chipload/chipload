# Copy, paste and mirror drawn shapes (crates/chipload-gui/src/app/copy_paste.rs).
# Drawn shapes are drawn in Chipload; imported ones come from a DXF, a picture or a text.

copy-paste-imported-no-copy = 导入的图形不能复制；只能复制绘制的图形
copy-paste-select-to-copy = 请选中要复制的绘制图形
copy-paste-copied = 已复制 { $count } 个图形

copy-paste-no-shapes = 剪贴板中没有图形
copy-paste-copy-first = 请先复制绘制的图形（Ctrl+C）
# $shapes: the new shapes' names, e.g. S4, S5.
copy-paste-pasted = 已粘贴 { $shapes }
# Followed by the reason on the next line.
copy-paste-cannot-paste = 无法粘贴：

copy-paste-imported-no-mirror = 导入的图形不能镜像；只能镜像绘制的图形
copy-paste-select-to-mirror = 请选中要镜像的绘制图形
copy-paste-mirrored = 已镜像
copy-paste-mirrored-drawn = 已镜像（所选中的导入图形保持不变）
# Followed by the reason on the next line.
copy-paste-cannot-mirror = 无法镜像：
copy-paste-instance-copied = 实例 #{ $number } 已复制：按 Ctrl+V 再放置一个相同实例
