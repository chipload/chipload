# File dialogs, typed-path prompts, the About window and the window title
# (crates/chipload-gui/src/app/dialogs.rs).

# Help > User guide, until the guide is published online. Keep the file names as they are.
dialogs-user-guide = 用户指南随每个版本附带 chipload-guide-<version>.zip（打开其中的 index.html）。源码构建方式：packaging/docs/build-book.sh。

# Names of file types in the system's file dialogs.
dialogs-filter-projects = Chipload 项目
dialogs-filter-dxf = 图纸文件 (DXF, SVG)
dialogs-filter-import = 图纸与模型 (DXF, SVG, STL)

dialogs-selector-copied = 选择器已复制到剪贴板

dialogs-about-title = 关于 Chipload
dialogs-about-appimage = Linux AppImage 还包含 libxkbcommon 和 libxcb-xkb（MIT 类许可）；其版权文件在 AppImage 内的 usr/share/doc/chipload/bundled。
dialogs-third-party = 第三方许可

# Asked when a DXF doesn't say whether it was drawn in millimetres or inches.
dialogs-units-title = 图纸单位
dialogs-units-unknown = { $file } 未声明使用的单位。
dialogs-units-question = 它是按什么单位绘制的？
# A button: the drawing was drawn in inches.
dialogs-inch = inch
dialogs-units-cancelled = 图纸未导入：其单位未知。
dialogs-px-title = 像素密度
dialogs-px-unknown = { $file } 只给出像素尺寸。
dialogs-px-question = 一英寸对应多少像素？
dialogs-px-96 = 96（Inkscape、浏览器）
dialogs-px-72 = 72（旧版 Illustrator）
dialogs-px-other = 其他：
dialogs-px-use = 使用
dialogs-px-cancelled = 图纸未导入：其尺寸未知。
dialogs-export-dxf-title = 导出图纸为 DXF
dialogs-export-dxf-inch = 以英寸导出（否则为 mm）
dialogs-export-dxf-hidden = 包含隐藏图层和分组
dialogs-export-dxf-construction = 包含构造几何（放于独立图层）
dialogs-export-dxf-selection = 仅导出所选图形
dialogs-export-dxf-save = 导出…
dialogs-export-dxf-path = 导出到路径…
dialogs-path-export-dxf = 要写入的 DXF：
dialogs-filter-dxf-file = DXF 图纸

dialogs-unsaved-title = 未保存的更改
dialogs-unsaved-body = 项目有未保存的更改。要先保存吗？
dialogs-save-hover = 保存，然后继续
dialogs-dont-save = 不保存
dialogs-dont-save-hover = 丢弃更改并继续

# Another program saved the open project's file.
dialogs-changed-title = { $file } 在磁盘上发生了变化
dialogs-changed-body = 另一个程序保存了此项目。加载它的版本吗？你的未保存更改按一次 Ctrl+Z 就能找回。
dialogs-load-it = 加载它
dialogs-load-it-hover = 显示文件中的版本；Ctrl+Z 恢复你的更改
dialogs-keep-mine = 保留我的
dialogs-keep-mine-hover = 保留你的更改；下次保存将覆盖该文件

# Windows where a file's path is typed in: a title and what to type.
dialogs-path-open-title = 按路径打开
dialogs-path-open = 一个 .chipload 项目，或 .dxf/.svg 文件：
dialogs-path-save-title = 保存项目
dialogs-path-save = 把项目保存到：
dialogs-path-export-title = 导出 G 代码
dialogs-path-export = 把校验过的 G 代码导出到：
dialogs-path-update-title = 更新图纸
dialogs-path-update = 该 DXF 或 SVG：
dialogs-path-image-title = 导入图片
dialogs-path-image = 一张图片（PNG、JPEG 或 BMP）：
dialogs-path-add-dxf-title = 添加 DXF 或 SVG
dialogs-path-add-dxf = 要加入项目的 DXF 或 SVG：
dialogs-path-update-dxf-title = 更新图纸文件
dialogs-path-update-dxf = DXF 或 SVG 的新版本：

# In the window's title bar, for a project never saved.
dialogs-title-new-project = 新项目

## Explode a DXF, join close ends (docs/specs/explode-and-join.md §5)

# $name is the DXF's name in the Browser.
dialogs-explode-title = 把 { $name } 分解为图形
dialogs-explode-body = 其图形将变为可编辑、移动和删除的绘制图形。工序仍加工相同的图形。项目将不再关联该 DXF 文件：之后无法再从 DXF 更新。
dialogs-explode-image-body = 其图形将变为可编辑、移动和删除的绘制图形。工序仍加工相同的图形。图片本身将从项目中移除：无法再次描摹。
dialogs-explode-text-body = 其字形将变为可编辑、移动和删除的绘制图形。工序仍加工相同的图形。文字内容将无法再编辑。
dialogs-explode-join = 连接间距小于
dialogs-explode = 分解
dialogs-followed-title =
    { $count ->
        [0] 有文字沿这些图形排布
       *[other] 有 { $count } 段文字沿这些图形排布
    }
dialogs-followed-body =
    { $texts }{ $count ->
        [0] 沿你正在删除的图形排布。把它保留在原处的直线上，还是一并删除？
       *[other] 沿你正在删除的图形排布。把它们保留在原处的直线上，还是一并删除？
    }
dialogs-followed-straighten = 保留，拉直
dialogs-followed-straighten-hover = 每段文字留在原位，改为沿直线排布
dialogs-followed-delete = 一并删除
dialogs-followed-delete-hover = 文字随图形一起删除
dialogs-join-title = 连接端点
dialogs-join-body = 所选 { $count } 个图形中，端点间距小于间隙的开放折线和样条曲线将合并为一条（同图层）。回到起点的链会自动闭合。样条曲线之间合并为样条曲线；与折线合并则为折线。
dialogs-join-body-all = 端点间距小于间隙的开放绘制折线和样条曲线将合并为一条（同图层）。回到起点的链会自动闭合。样条曲线之间合并为样条曲线；与折线合并则为折线。
dialogs-join-gap = 连接间距小于
dialogs-join = 连接

# V-carve inlays (docs/specs/vcarve-inlay.md §4)
inlay-ribbon = 镶嵌…
inlay-ribbon-hover = 为所选图形生成 V 雕镶嵌：此处挖槽，另一块板材上生成镜像的镶件，粘入槽中
inlay-menu = 新建镶嵌…
inlay-title = V 雕镶嵌
inlay-body = 所选图形在本板材上加工为挖槽，并在新装夹（一块独立板材）上镜像加工为镶件。镶件面朝下粘入槽中，其背面再刨平。
inlay-vbit = V 刀
inlay-none = 无
inlay-depth = 挖槽深度
inlay-depth-hover = 槽在底板上切多深
inlay-plug-start = 镶件起始深度
inlay-plug-start-hover = 镶件轮廓在其板材上切多深：镶件面陷入槽中该深度，其余槽深留给胶层
inlay-gap = 胶层间隙
inlay-gap-hover = 镶件板材再多切多深，使其背面高出底板该距离，为挤出的胶水留出空间
inlay-floor = 槽底立铣刀
inlay-floor-hover = 两者槽底加工共用的立铣刀。镶件的通道大部分是槽底
inlay-thickness = 镶件板材厚度
inlay-thickness-hover = 切镶件所用板材。其通道下剩余的部分在刨平前保持镶件完整
inlay-make = 生成镶嵌
inlay-no-vbit = 请选择 V 刀：项目和你的刀具库中都没有
inlay-made = 镶嵌已生成：工序 { $pocket } 为挖槽，工序 { $plug } 为镶件，位于装夹 { $setup }，其部件左右镜像。
inlay-refused = 无法生成镶嵌。
# New sign… (docs/specs/sign-maker.md §3).
sign-title = 新建标牌
sign-body = 文字、随文字变化的边框，以及加工标牌的所有工序，生成在一个独立部件中。之后各项均可修改。
sign-words = 文字
sign-round = 文字
sign-round-hover = 圆形边框时：第一行沿圆的顶部，第二行沿底部，其余居中直线排列；边框为环绕文字的圆
sign-round-straight = 直排
sign-round-round = 环排
sign-words-hint = 标牌的内容；按回车换行
sign-around = 环绕所选内容
sign-around-body = { $count ->
    [0] 标牌环绕所选图形，该图形用 V 刀雕刻。边框随其变化，重新描摹的图片也随其变化。
   *[other] 标牌环绕所选的 { $count } 个图形，它们用 V 刀雕刻。边框随其变化，重新描摹的图片也随其变化。
}
sign-around-words = 改为输入文字
sign-around-words-hover = 改为围绕新文字生成标牌，与未选中任何图形时相同
sign-font = 字体
sign-height = 高度
sign-size = 尺寸
sign-size-hover = 适配文字：标牌围绕给定字高的字母生长。固定：标牌为给定尺寸，字母取能在边框和边距内放下的最大高度
sign-size-fit = 适配文字
sign-size-fixed = 固定
sign-outer-size = 外形尺寸
sign-diameter = 直径
sign-letters = 字高
sign-letters-hover = 字母的高度：默认为能在边框和边距内放下的最大值，也可自行输入
sign-letters-fits = 可容纳：{ $height }
sign-letters-most = 可容纳的最大值
sign-letters-fit = 适配
sign-letters-fit-hover = 回到可容纳的最大值
sign-letters-too-tall = 超出可容纳高度：文字超出了边框
sign-style = 样式
sign-style-hover = 阴刻：字母用 V 刀雕刻。阳刻：最内边框内的背景绕字母铣低。镶嵌：字母从第二块板材镶入。
sign-style-engraved = 阴刻
sign-style-raised = 阳刻
sign-style-inlay = 镶嵌
sign-relief = 背景深度
sign-relief-hover = 阳刻字母周围的背景用立铣刀切多深
sign-engrave-depth = 雕刻深度
sign-engrave-depth-hover = 使用单线字体时：V 刀沿笔画中线切多深
sign-edge = 边缘
sign-edge-chamfer = 倒角
sign-edge-hover = 标牌轮廓外围该宽度的倒角，在切除标牌前用 V 刀切出
sign-vbit = V 刀
sign-end-mill = 立铣刀
wizard-library-tool-hover = 来自你的刀具库：确认时才复制进项目，之前不会
wizard-library-tool-gone = 从库中选择的刀具已不在库中：请重新选择
two-sided-title = 双面
two-sided-body = 板材先加工一个面，翻面后再加工另一面。穿过翻转轴上两个销孔的定位销保证精确复位。
two-sided-front = 正面
two-sided-front-hover = 先加工的装夹，面朝上；背面是同一块板材翻面
two-sided-diameter = 销钉直径
two-sided-diameter-hover = 定位销的直径：销孔按该尺寸切穿板材
two-sided-depth = 深入垫板
two-sided-depth-hover = 销孔切入垫板的深度，供销钉插入
two-sided-tool = 加工用刀
two-sided-tool-hover = 与销钉同径的钻头钻孔；立铣刀镗孔（孔径至少为刀具直径的 1.2 倍）
two-sided-tool-automatic = 按孔自动选择
two-sided-zero = 工件零点
two-sided-zero-check = 设在第一个销上
two-sided-zero-hover = 正面的工件零点位于第一个销的中心：翻面后销钉落在原孔上，两面精确共用零点
two-sided-board-grows = 适配图纸的板材沿翻转轴方向增大 { $grows } 以容纳销钉：请按新尺寸下料。
two-sided-make = 生成背面
two-sided-change = 修改背面
two-sided-made = 已添加 { $back }。
two-sided-made-pins = 已添加 { $back }，工序 { $number } 加工其销孔。
two-sided-changed = 已修改 { $back }。
two-sided-refused = 无法生成背面
sign-board = 板材
sign-fit-board = 环绕标牌适配
sign-fit-board-hover = 毛坯按此边距和厚度围绕图纸适配。关闭：毛坯保持不变。
sign-thickness = 厚度
sign-board-margin = 边距
sign-adds = 将添加：{ $operations }
sign-make = 生成标牌
sign-no-tools = 请选择 V 刀和立铣刀（项目的或你刀具库中的）。
sign-made = 标牌已生成：{ $count } 个工序，位于独立部件中。修改文字，边框随之变化。
sign-signs = 标牌数量
sign-signs-one = 一块
sign-signs-list = 按名单批量
sign-signs-list-hover = 名单每一行生成同一款标牌：名牌、门牌、标签。一个部件加工全部，只换一次刀
sign-list-hint = ANNA BERG | ROOM 12
sign-list-help = 每行一个标牌。| 分出标牌的第二行，前后有无空格均可：ANNA BERG | ROOM 12
sign-drawing = 正在绘制标牌…
sign-making = 正在生成标牌…
sign-list-count = { $count } 块标牌，按网格排布
sign-list-made = 已在一个部件中生成 { $count } 块标牌：{ $operations } 个工序加工全部。修改姓名，边框随之变化。
sign-refused = 无法生成标牌。
inlay-mark-gap = 背面，高出 { $gap }
inlay-mark-surface = 表面
inlay-mark-face = 镶件面，{ $depth }
inlay-mark-pocket = 挖槽，{ $depth }
