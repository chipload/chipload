# A part's instances, from a grid or placed one by one (crates/chipload-pipeline, docs/specs/instances.md and
# parts.md), as the command line and the setup sheet tell them.

# A part with its instances (docs/specs/instances.md): $count in all, the part itself
# counted; $turned and $mirrored how many of them are; $order one of the two below.
pipeline-instances = 共 { $count } 个{ $turned ->
    [0] {""}
   *[other] ，其中旋转 { $turned } 个
}{ $mirrored ->
    [0] {""}
   *[other] ，其中镜像 { $mirrored } 个
}，{ $order }
pipeline-copies-by-operation = 按工序逐个加工
pipeline-instances-by-instance = 逐实例加工
# A part without instances: cut once.
pipeline-copies-one = 单件
# A part of the project, numbered from 1, with its name and its instances.
pipeline-copies-part = 部件 { $number } { $name }：{ $copies }
# The same, for a part switched off.
pipeline-copies-part-off = 部件 { $number } { $name }：{ $copies }，已停用：不加工
