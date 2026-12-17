# SVG import (docs/specs/svg-import.md).
svg-error-too-large = SVG 大于 { $most }
# $reason is the parser's own words, in English.
svg-error-unreadable = 不是可读取的 SVG：{ $reason }
svg-error-crashed = SVG 解析器处理此文件时崩溃
svg-error-too-deep = 元素嵌套深度超过 { $most }
svg-error-needs-scale = SVG 未给出真实尺寸（只有像素）：请选择其像素密度，96（Inkscape、浏览器）或 72（旧版 Illustrator）
svg-error-scale = 缩放比例或像素密度必须大于 0，当前为 { $got }
svg-error-too-many = SVG 有 { $count } 个图形，超过上限 { $most }
svg-error-far-out = { $element } 中有坐标不是数字，或距原点超过 { $most }
svg-error-huge-number = { $element } 中有超出 { $most } 的数值（按文件自身单位）
svg-px-chosen = SVG 未给出真实尺寸；按所选 { $px } 像素/英寸读取
svg-text-left-out = 已忽略 { $count } 段文字：请在编辑器中把文字转为路径（Inkscape：路径 > 对象转路径；Illustrator：创建轮廓），或使用 Chipload 自带文字
svg-images-left-out = 已忽略 { $count } 张图片；用于描摹的图片需单独添加
svg-clips-ignored = 已忽略 { $count } 个剪裁路径或蒙版：被其剪裁的内容按原样完整导入
svg-hidden-paths = 导入了 { $count } 条在文件中不显示的路径（无填充且无描边，或被隐藏）
svg-empty-dropped = 已忽略 { $count } 条无长度的子路径
