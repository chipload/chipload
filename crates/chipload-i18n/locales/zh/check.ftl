# Findings of the independent G-code checker (crates/chipload-check): what it found wrong
# or worth a warning in a G-code program. Words of G-code (G0, G21, M6, F, P, T, X, Z…)
# are never translated. A length argument brings its own unit ("-3.000 mm"); a number
# written after a G-code letter without a unit is the program's own number.

## Reading a line

check-unbalanced-comment = 注释括号不配对或嵌套
# $text is the part of the line that could not be read, in quotes.
check-cannot-parse = 无法解析 { $text }
check-after-end = 程序结束（M30）之后还有代码
check-absolute-arc-centres = 不支持 G90.1（圆心绝对坐标）
# $word is a G or M code, such as G43 or M7.5.
check-not-supported = { $word } 不受支持
# $letter is a letter of G-code, such as X or F.
check-word-twice = 一行中 { $letter } 出现两次
check-unsupported-word = 不支持的代码字 { $letter }
check-several-motions = 一行中出现多个运动指令

## Units and modes

# $code is G20 or G21; $units the units it sets, "mm" or "inch".
check-units-changed = { $code } 在程序中途把单位改为 { $units ->
        [inch] inch
       *[mm] mm
    }
# $code is G20 or G21, $units the units it sets and $machine the machine's G-code units,
# each "mm" or "inch".
check-units-differ = { $code }（{ $units ->
        [inch] inch
       *[mm] mm
    }），但机床的 G 代码单位是 { $machine ->
        [inch] inch
       *[mm] mm
    }
# $feed is the number after F.
check-feed-not-positive = 进给 F{ $feed } 必须为正数
check-relative = 不支持 G91（相对坐标）
# $tool is the number after T.
check-tool-not-whole = T{ $tool } 必须是整数刀号
check-start-without-speed = 换刀后启动主轴时未给转速（S）
check-dwell-without-p = G4 暂停缺少 P 参数
check-blend-and-dwell = G64 与 G4 出现在同一行：P 含义不明确
# G64 P lets the controller round corners. $p is the number after P, $most a length.
check-blend-too-far = G64 P{ $p } 允许控制器偏离路径超过 { $most }
# $most is the largest number P may have.
check-blend-without-p = G64 未带 P，控制器可无限制地圆滑拐角（请使用 P，最大 { $most }）
check-no-motion-mode = 轴坐标字前没有运动指令

## Tool changes

check-change-without-tool = 换刀（M6）缺少刀号（T）
# $tool is the tool number after T.
check-change-unknown-tool = 换刀（M6）指向 T{ $tool }，不是本项目的刀具
check-change-spindle-on = 换刀（M6）时主轴仍在转（先用 M5 停转）
check-change-below-safe = 换刀（M6）时 Z 低于安全高度（先抬刀）

## Moves

check-motion-before-units = 在 G21（mm）或 G20（inch）之前就出现了运动
check-motion-before-absolute = 在 G90（绝对坐标）之前就出现了运动
check-rapid-below-safe = Z 低于安全高度时 XY 快移（先抬刀）
# $z is a height with its unit, written after Z: "Z-3.000 mm".
check-rapid-into-material = 快移到 Z{ $z }，低于毛坯顶面（快速移动切入材料）
check-cut-without-feed = 切削移动未设置进给
check-cut-spindle-off = 主轴停转时进行切削移动
check-cut-unknown-position = 起点位置未知的切削移动
# $z is a height with its unit, written after Z; $bottom the stock bottom's height and
# $allowed how far below it moves may go.
check-below-stock-too-far = Z{ $z } 低于毛坯底面（{ $bottom }）超过允许值 { $allowed }
check-arc-without-centre = 圆弧缺少 I/J 圆心偏移
check-arc-unknown-position = 起点位置未知的圆弧
check-arc-full-circle = 圆弧起点与终点重合（一条指令画整圆）
# $start and $end are the arc's radius at its two ends.
check-arc-radius-mismatch = 圆弧半径不一致：起点 { $start }，终点 { $end }

## The whole program

# $deepest is the lowest height, written after Z; $bottom the stock bottom's height and
# $allowed how far below it moves may go.
check-below-stock = { $count } 次移动低于毛坯底面（最深 Z{ $deepest }，底面 { $bottom }），在允许值 { $allowed } 之内
check-in-dowel-holes = { $count } 次移动深入定位销孔，最深至 Z{ $deepest }，在销钉所需深度之内
check-into-dowel-pin = { $count } 次移动切到 ({ $x }, { $y }) 处的定位销——加工背面时销钉还立在板材上：请把销孔移到切削区域之外
check-outside-stock = { $count } 次切削移动落在毛坯之外（已按刀具半径外扩）
check-no-travel = 未设置机床行程；未检查行程限制
# $axis is X, Y or Z; $span how far the program moves along it, $travel how far the
# machine can.
check-travel-exceeded = { $axis } 方向移动范围 { $span } 超出机床行程 { $travel }
check-no-end = 缺少程序结束（M30）
