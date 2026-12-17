# Texts of the app that name a length or its unit, which follow the display units
# (Settings > Units): $unit is "mm" or "in", a length argument brings its own unit
# ("10 mm", "0.3937 in").

# Where X, Y and Z zero are, after "Work zero:". $at is one of the work zero choices
# ("stock bottom left"), $point where that is in the drawing ("(0.000, 0.000) mm"), $z one
# of the two below.
units-text-work-zero = { $at } = 图纸 { $point }，Z0 = { $z }
units-text-zero-stock-top = 毛坯顶面
units-text-zero-stock-bottom = 毛坯底面

# Edit > Paste. $shift: how far a paste lands from the copied shapes.
units-text-paste-hover = 距被复制图形向右上方偏移 { $shift }；在画布上按 Ctrl+V 则粘贴到光标处
# $diameter: the new tool's diameter.
units-text-new-tool-hover = 一把 { $diameter } 立铣刀供编辑；工序在其“刀具”行中选择它
units-text-oversize-hover = 比图纸多切多少，{ $unit }（文件中的 clearance）：正值使挖槽变大或部件变小，负值为后续加工留余量。须小于刀具半径。其他 CAM 软件把相反方向的量称为“预留量”。
units-text-picture-position-hover = 图像框的左下角坐标，{ $unit }
units-text-text-position-corner-hover = 文字框的左下角坐标，{ $unit }
units-text-text-position-centre-hover = 文字框的中心坐标，{ $unit }
units-text-dxf-position-hover = 图纸框的左下角坐标，{ $unit }。在 Chipload 中绘制的图形和其他图纸文件不移动。
units-text-pitch-hover = 副本之间的间距，{ $unit }。负值表示向左或向下增长。
