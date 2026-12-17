# The material-removal simulation's lines in the report (crates/chipload-pipeline,
# docs/specs/simulation.md §5). A length argument brings its own unit ("0.5 mm").
# The lines under the first start with spaces, written {"  "}: keep them, they indent the line.

# $volume: cubic centimetres removed; $cell: a cell's size; $columns × $rows cells.
pipeline-simulation-removed = 仿真：已去除 { $volume } cm³，单元尺寸 { $cell }（{ $columns } × { $rows }）
# $z: the lowest height cut; $depth: how far that is below the stock top.
pipeline-simulation-deepest = {"  "}最深切削：Z{ $z }（低于毛坯顶面 { $depth }）
pipeline-simulation-nothing-cut = {"  "}未切削任何材料
pipeline-simulation-below-bottom = {"  "}切削到毛坯底面以下 { $depth }（切入垫板）
pipeline-simulation-through = {"  "}已切穿：{ $area } cm²
pipeline-simulation-sides-meet = {"  "}两面相遇：两面切削合计切穿 { $area } cm²
pipeline-simulation-drill-point = {"  "}钻孔按 118° 钻尖角仿真
pipeline-simulation-vbit-angle = {"  "}未设角度的 V 刀按 90° 仿真
