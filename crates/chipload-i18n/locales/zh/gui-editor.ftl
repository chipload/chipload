# The operations being edited: names given to new operations, and the short description
# of what an operation cuts (crates/chipload-gui/src/editor.rs).

# The name of a duplicated operation.
editor-name-copy = { $name }（副本）

# What an operation cuts, shown in the operation list. The stock is the material block.
editor-summary-whole-stock = 整个毛坯
# Where the shapes come from: a DXF file, a traced picture or a text, by number.
editor-summary-dxf = 图纸 { $id }
editor-summary-image = 图像 { $id }
editor-summary-model = 模型 { $id }
editor-summary-text = 文字 { $id }
editor-summary-group = 组合 { $id }
# A drawing layer (user's name); the source is one of the three texts above.
editor-summary-layer = 图层 { $layer }
editor-summary-layer-of = { $source } 的图层 { $layer }
editor-summary-all-of = { $source } 的全部
# Some of the source's shapes were left out of the operation.
editor-summary-left-out = { $source }，但 { $count } 个未纳入
editor-summary-not-in-drawing = 不在图纸中的图形
editor-summary-no-geometry = 无几何图形

# 新增（v0.44.0）：拾取文字后一起加工时的自动组合
editing-grouped-for-op = 已把所选文字和图形组合为“{ $name }”：文字变化时工序随之更新
editing-traced-with-others = 描摹图形不能与其他图形一起加工：请只选图片本身，或只选其他图形
editing-group-refused = 无法为该工序组合图形
editing-op-refused = 工序未添加：项目无法连同其图形一起保存

# What an operation still lacks, under its field and in the list of problems. "Use
# selection" is the button that gives the operation the selected shapes.
editor-choose-side = 请选择轮廓加工侧（内侧、外侧或沿线）
editor-no-geometry = 无几何图形：请选中轮廓，然后点击“使用所选”
